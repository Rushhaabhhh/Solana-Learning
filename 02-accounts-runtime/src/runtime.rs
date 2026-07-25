//! In-memory Solana Bank with atomic transaction execution, rollback snapshots,
//! Compute Unit metering, lamport conservation, and read-only enforcement.

use crate::account::{Account, AccountMeta, RuntimeError, Transaction};
use crate::system_program::process_system_instruction;
use core_primitives::rent::minimum_balance_for_rent_exemption;
use core_primitives::Pubkey;
use std::collections::{HashMap, HashSet};

pub type ProgramEntrypoint =
    fn(&mut ExecutionContext<'_>, &[AccountMeta], &[u8]) -> Result<(), RuntimeError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionReceipt {
    pub compute_units_consumed: u64,
    pub logs: Vec<String>,
}

/// Mutable execution context passed into every invoked program.
pub struct ExecutionContext<'a> {
    pub accounts: &'a mut HashMap<Pubkey, Account>,
    pub current_program_id: Pubkey,
    pub slot: u64,
    pub unix_timestamp: i64,
    pub compute_units_used: u64,
    pub compute_unit_limit: u64,
    pub logs: Vec<String>,
}

impl<'a> ExecutionContext<'a> {
    pub fn consume_cu(&mut self, units: u64) -> Result<(), RuntimeError> {
        let next = self.compute_units_used.checked_add(units).ok_or(
            RuntimeError::ComputeBudgetExceeded {
                used: u64::MAX,
                limit: self.compute_unit_limit,
            },
        )?;
        if next > self.compute_unit_limit {
            return Err(RuntimeError::ComputeBudgetExceeded {
                used: next,
                limit: self.compute_unit_limit,
            });
        }
        self.compute_units_used = next;
        Ok(())
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
    }

    pub fn get_account(&self, key: &Pubkey) -> Option<&Account> {
        self.accounts.get(key)
    }

    pub fn get_account_mut(&mut self, key: &Pubkey) -> Result<&mut Account, RuntimeError> {
        self.accounts
            .get_mut(key)
            .ok_or(RuntimeError::AccountNotFound(*key))
    }

    pub fn get_or_create_system_account(&mut self, key: Pubkey) -> &mut Account {
        self.accounts
            .entry(key)
            .or_insert_with(|| Account::new(0, 0, Pubkey::SYSTEM_PROGRAM_ID))
    }

    pub fn insert_account(&mut self, key: Pubkey, account: Account) {
        self.accounts.insert(key, account);
    }
}

/// Simulated Solana Validator Bank (accounts database + native/BPF program registry).
pub struct Bank {
    pub accounts: HashMap<Pubkey, Account>,
    pub programs: HashMap<Pubkey, ProgramEntrypoint>,
    pub slot: u64,
    pub unix_timestamp: i64,
}

impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}

impl Bank {
    pub fn new() -> Self {
        let mut bank = Self {
            accounts: HashMap::new(),
            programs: HashMap::new(),
            slot: 1,
            unix_timestamp: 1_750_000_000,
        };
        bank.deploy_program(Pubkey::SYSTEM_PROGRAM_ID, process_system_instruction);
        bank
    }

    pub fn advance_slot(&mut self, slots: u64, seconds: i64) {
        self.slot += slots;
        self.unix_timestamp += seconds;
    }

    /// Airdrops lamports to a wallet (test/genesis helper, equivalent to `solana airdrop`).
    pub fn airdrop(&mut self, pubkey: Pubkey, lamports: u64) {
        let acc = self
            .accounts
            .entry(pubkey)
            .or_insert_with(|| Account::new(0, 0, Pubkey::SYSTEM_PROGRAM_ID));
        acc.lamports += lamports;
    }

    pub fn set_account(&mut self, pubkey: Pubkey, account: Account) {
        self.accounts.insert(pubkey, account);
    }

    pub fn get_account(&self, pubkey: &Pubkey) -> Option<&Account> {
        self.accounts.get(pubkey)
    }

    pub fn deploy_program(&mut self, program_id: Pubkey, entrypoint: ProgramEntrypoint) {
        self.programs.insert(program_id, entrypoint);
        self.accounts.entry(program_id).or_insert_with(|| {
            Account::new_executable(minimum_balance_for_rent_exemption(0), program_id)
        });
    }

    fn total_lamports(accounts: &HashMap<Pubkey, Account>) -> u128 {
        accounts.values().map(|a| a.lamports as u128).sum()
    }

    /// Executes an atomic transaction.
    ///
    /// Guarantees:
    /// 1. All instruction signers must be present in `tx.signers`.
    /// 2. Compute unit budget is strictly metered.
    /// 3. Total lamports across the entire ledger are conserved.
    /// 4. Accounts not declared `is_writable` cannot be mutated.
    /// 5. Any surviving account with `lamports > 0` must remain rent-exempt.
    /// 6. Any error rolls back the ENTIRE ledger state to the pre-transaction snapshot.
    pub fn execute_transaction(
        &mut self,
        tx: &Transaction,
    ) -> Result<TransactionReceipt, RuntimeError> {
        let snapshot = self.accounts.clone();
        let lamports_before = Self::total_lamports(&snapshot);
        let signer_set: HashSet<Pubkey> = tx.signers.iter().copied().collect();

        // Collect all writable accounts declared anywhere in the transaction
        let mut writable_set: HashSet<Pubkey> = HashSet::new();
        for ix in &tx.instructions {
            for meta in &ix.accounts {
                if meta.is_signer && !signer_set.contains(&meta.pubkey) {
                    return Err(RuntimeError::MissingRequiredSignature(meta.pubkey));
                }
                if meta.is_writable {
                    writable_set.insert(meta.pubkey);
                }
            }
        }

        let mut cu_used = 0u64;
        let mut logs = Vec::new();

        for ix in &tx.instructions {
            let Some(&entrypoint) = self.programs.get(&ix.program_id) else {
                self.accounts = snapshot;
                return Err(RuntimeError::ProgramNotFound(ix.program_id));
            };

            let mut ctx = ExecutionContext {
                accounts: &mut self.accounts,
                current_program_id: ix.program_id,
                slot: self.slot,
                unix_timestamp: self.unix_timestamp,
                compute_units_used: cu_used,
                compute_unit_limit: tx
                    .compute_unit_limit
                    .min(crate::account::MAX_COMPUTE_UNIT_LIMIT),
                logs,
            };

            let res = entrypoint(&mut ctx, &ix.accounts, &ix.data);
            cu_used = ctx.compute_units_used;
            logs = ctx.logs;

            if let Err(err) = res {
                self.accounts = snapshot;
                return Err(err);
            }
        }

        // Post-execution runtime invariant #1: global lamport conservation
        let lamports_after = Self::total_lamports(&self.accounts);
        if lamports_before != lamports_after {
            self.accounts = snapshot;
            return Err(RuntimeError::LamportBalanceMismatch {
                before: lamports_before,
                after: lamports_after,
            });
        }

        // Post-execution runtime invariant #2 & #3: read-only immutability & rent-exemption
        let all_keys: HashSet<Pubkey> = snapshot
            .keys()
            .chain(self.accounts.keys())
            .copied()
            .collect();
        for key in all_keys {
            let before = snapshot.get(&key);
            let after = self.accounts.get(&key);
            if before != after {
                if !writable_set.contains(&key) {
                    self.accounts = snapshot;
                    return Err(RuntimeError::ReadonlyAccountModified(key));
                }
                if let Some(acc) = after {
                    if !acc.is_rent_exempt() {
                        let required = minimum_balance_for_rent_exemption(acc.data.len());
                        let lamports = acc.lamports;
                        self.accounts = snapshot;
                        return Err(RuntimeError::NotRentExempt {
                            pubkey: key,
                            lamports,
                            required,
                        });
                    }
                }
            }
        }

        // Reap 0-lamport closed accounts (Solana garbage collection)
        self.accounts.retain(|_, acc| acc.lamports > 0);

        Ok(TransactionReceipt {
            compute_units_consumed: cu_used,
            logs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system_program::SystemInstruction;
    use core_primitives::LAMPORTS_PER_SOL;

    #[test]
    fn system_create_account_and_transfer_succeeds_and_conserves_lamports() {
        let mut bank = Bank::new();
        let alice = Pubkey::from_seed_label("alice");
        let bob = Pubkey::from_seed_label("bob");
        let data_acc = Pubkey::from_seed_label("data_acc");
        let custom_prog = Pubkey::from_seed_label("custom_prog");

        bank.airdrop(alice, 5 * LAMPORTS_PER_SOL);
        let rent = minimum_balance_for_rent_exemption(64);

        let tx = Transaction::new(
            vec![
                SystemInstruction::create_account_ix(alice, data_acc, rent, 64, custom_prog),
                SystemInstruction::transfer_ix(alice, bob, LAMPORTS_PER_SOL),
            ],
            vec![alice, data_acc],
        );

        let receipt = bank.execute_transaction(&tx).unwrap();
        assert_eq!(receipt.compute_units_consumed, 300);
        assert_eq!(bank.get_account(&bob).unwrap().lamports, LAMPORTS_PER_SOL);
        let created = bank.get_account(&data_acc).unwrap();
        assert_eq!(created.owner, custom_prog);
        assert_eq!(created.data.len(), 64);
    }

    #[test]
    fn atomic_rollback_reverts_first_instruction_when_second_fails() {
        let mut bank = Bank::new();
        let alice = Pubkey::from_seed_label("alice");
        let bob = Pubkey::from_seed_label("bob");
        let charlie = Pubkey::from_seed_label("charlie");

        bank.airdrop(alice, 2 * LAMPORTS_PER_SOL);

        // Instruction 1 transfers 1 SOL to Bob (valid), Instruction 2 tries to transfer 5 SOL to Charlie (fails).
        let tx = Transaction::new(
            vec![
                SystemInstruction::transfer_ix(alice, bob, LAMPORTS_PER_SOL),
                SystemInstruction::transfer_ix(alice, charlie, 5 * LAMPORTS_PER_SOL),
            ],
            vec![alice],
        );

        let err = bank.execute_transaction(&tx).unwrap_err();
        assert!(matches!(err, RuntimeError::InsufficientFunds { .. }));
        // Full rollback: Alice still has 2 SOL, Bob was never created!
        assert_eq!(
            bank.get_account(&alice).unwrap().lamports,
            2 * LAMPORTS_PER_SOL
        );
        assert!(bank.get_account(&bob).is_none());
    }
}
#[cfg(test)]
mod budget_tests {
    use super::*;
    use crate::SystemInstruction;
    use core_primitives::LAMPORTS_PER_SOL;

    #[test]
    fn insufficient_compute_budget_preserves_account_state() {
        let mut bank = Bank::new();
        let payer = Pubkey::from_seed_label("payer");
        let payee = Pubkey::from_seed_label("payee");
        bank.airdrop(payer, 2 * LAMPORTS_PER_SOL);
        let tx = Transaction::new(
            vec![SystemInstruction::transfer_ix(
                payer,
                payee,
                LAMPORTS_PER_SOL,
            )],
            vec![payer],
        )
        .with_compute_limit(100);
        assert!(matches!(
            bank.execute_transaction(&tx),
            Err(RuntimeError::ComputeBudgetExceeded { .. })
        ));
        assert_eq!(
            bank.get_account(&payer).unwrap().lamports,
            2 * LAMPORTS_PER_SOL
        );
        assert!(bank.get_account(&payee).is_none());
    }
}
