//! Cross-Program Invocation (CPI) Engine with Call-Stack Depth, Privilege Inheritance,
//! and `invoke_signed` PDA Signature Verification.
//!
//! Models Solana's exact CPI rules:
//! 1. Maximum CPI nesting depth = `4` (top-level depth 0 -> max nested callee depth 4).
//! 2. Privilege rules:
//!    - A caller cannot escalate a read-only account to `is_writable = true` in a CPI.
//!    - A caller cannot escalate a non-signer to `is_signer = true` UNLESS it proves
//!      PDA ownership via `invoke_signed` with `signer_seeds` under `caller_program_id`.
//! 3. Base CPI overhead costs `1_000` Compute Units per invocation.

use crate::pda::{create_program_address, PdaError};
use accounts_runtime::{Account, AccountMeta, Bank, Instruction, RuntimeError};
use core_primitives::Pubkey;
use std::collections::{HashMap, HashSet};

pub const MAX_CPI_DEPTH: usize = 4;
pub const CPI_BASE_CU: u64 = 1_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CpiError {
    MaxDepthExceeded { depth: usize, max: usize },
    PrivilegeEscalationWritable(Pubkey),
    PrivilegeEscalationSigner(Pubkey),
    InvalidPdaSigner(PdaError),
    ProgramNotFound(Pubkey),
    Runtime(RuntimeError),
}

impl From<RuntimeError> for CpiError {
    fn from(value: RuntimeError) -> Self {
        Self::Runtime(value)
    }
}

pub type CpiProgramEntrypoint =
    fn(&mut CpiContext<'_>, &[AccountMeta], &[u8]) -> Result<(), CpiError>;

/// Active execution frame passed into CPI-capable programs.
pub struct CpiContext<'a> {
    accounts: &'a mut HashMap<Pubkey, Account>,
    programs: &'a HashMap<Pubkey, CpiProgramEntrypoint>,
    caller_program_id: Pubkey,
    depth: usize,
    compute_units_used: u64,
    compute_unit_limit: u64,
    logs: Vec<String>,
    caller_signers: HashSet<Pubkey>,
    caller_writables: HashSet<Pubkey>,
}

impl<'a> CpiContext<'a> {
    pub fn consume_cu(&mut self, units: u64) -> Result<(), CpiError> {
        let next = self
            .compute_units_used
            .checked_add(units)
            .ok_or(RuntimeError::ArithmeticOverflow)?;
        if next > self.compute_unit_limit {
            return Err(CpiError::Runtime(RuntimeError::ComputeBudgetExceeded {
                used: next,
                limit: self.compute_unit_limit,
            }));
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

    pub fn get_account_mut(&mut self, key: &Pubkey) -> Result<&mut Account, CpiError> {
        if !self.caller_writables.contains(key) {
            return Err(CpiError::PrivilegeEscalationWritable(*key));
        }
        self.accounts
            .get_mut(key)
            .ok_or(CpiError::Runtime(RuntimeError::AccountNotFound(*key)))
    }

    /// Standard CPI (`invoke`): inherits caller's signer and writable privileges only.
    pub fn invoke(&mut self, instruction: &Instruction) -> Result<(), CpiError> {
        self.invoke_signed(instruction, &[])
    }

    /// PDA-signed CPI (`invoke_signed`): derives each PDA from `signer_seeds` using
    /// `self.caller_program_id` and grants those PDAs temporary `is_signer = true`
    /// privileges inside the callee instruction.
    pub fn invoke_signed(
        &mut self,
        instruction: &Instruction,
        signer_seeds: &[&[&[u8]]],
    ) -> Result<(), CpiError> {
        let next_depth = self.depth + 1;
        if next_depth > MAX_CPI_DEPTH {
            return Err(CpiError::MaxDepthExceeded {
                depth: next_depth,
                max: MAX_CPI_DEPTH,
            });
        }
        self.consume_cu(CPI_BASE_CU)?;

        // Derive every PDA authorized by the current calling program
        let mut derived_pda_signers: HashSet<Pubkey> = HashSet::new();
        for seeds in signer_seeds {
            let pda = create_program_address(seeds, &self.caller_program_id)
                .map_err(CpiError::InvalidPdaSigner)?;
            derived_pda_signers.insert(pda);
        }

        // Validate privilege inheritance & build callee privilege sets
        let mut callee_signers = HashSet::new();
        let mut callee_writables = HashSet::new();
        for meta in &instruction.accounts {
            if meta.is_writable {
                if !self.caller_writables.contains(&meta.pubkey) {
                    return Err(CpiError::PrivilegeEscalationWritable(meta.pubkey));
                }
                callee_writables.insert(meta.pubkey);
            }
            if meta.is_signer {
                let authorized = self.caller_signers.contains(&meta.pubkey)
                    || derived_pda_signers.contains(&meta.pubkey);
                if !authorized {
                    return Err(CpiError::PrivilegeEscalationSigner(meta.pubkey));
                }
                callee_signers.insert(meta.pubkey);
            }
        }

        let Some(&callee_entry) = self.programs.get(&instruction.program_id) else {
            return Err(CpiError::ProgramNotFound(instruction.program_id));
        };

        self.logs.push(format!(
            "Program {} invoke [{}]",
            instruction.program_id,
            next_depth + 1
        ));

        let mut child_ctx = CpiContext {
            accounts: self.accounts,
            programs: self.programs,
            caller_program_id: instruction.program_id,
            depth: next_depth,
            compute_units_used: self.compute_units_used,
            compute_unit_limit: self.compute_unit_limit,
            logs: std::mem::take(&mut self.logs),
            caller_signers: callee_signers,
            caller_writables: callee_writables,
        };

        let result = callee_entry(&mut child_ctx, &instruction.accounts, &instruction.data);
        self.compute_units_used = child_ctx.compute_units_used;
        self.logs = child_ctx.logs;
        result?;

        self.logs
            .push(format!("Program {} success", instruction.program_id));
        Ok(())
    }
}

/// Standalone CPI-aware runtime built atop `accounts_runtime::Bank` storage.
pub struct CpiRuntime {
    pub bank: Bank,
    programs: HashMap<Pubkey, CpiProgramEntrypoint>,
}

impl Default for CpiRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl CpiRuntime {
    pub fn new() -> Self {
        Self {
            bank: Bank::new(),
            programs: HashMap::new(),
        }
    }

    pub fn register_program(&mut self, program_id: Pubkey, entry: CpiProgramEntrypoint) {
        self.programs.insert(program_id, entry);
    }

    /// Executes a top-level instruction with atomic rollback on any CPI error.
    pub fn execute_instruction(
        &mut self,
        instruction: &Instruction,
        tx_signers: &[Pubkey],
        cu_limit: u64,
    ) -> Result<(u64, Vec<String>), CpiError> {
        let snapshot = self.bank.accounts.clone();
        let signer_set: HashSet<Pubkey> = tx_signers.iter().copied().collect();
        let mut top_writables = HashSet::new();
        let mut top_signers = HashSet::new();

        for meta in &instruction.accounts {
            if meta.is_signer {
                if !signer_set.contains(&meta.pubkey) {
                    return Err(CpiError::PrivilegeEscalationSigner(meta.pubkey));
                }
                top_signers.insert(meta.pubkey);
            }
            if meta.is_writable {
                top_writables.insert(meta.pubkey);
            }
        }

        let Some(&entry) = self.programs.get(&instruction.program_id) else {
            return Err(CpiError::ProgramNotFound(instruction.program_id));
        };

        let mut ctx = CpiContext {
            accounts: &mut self.bank.accounts,
            programs: &self.programs,
            caller_program_id: instruction.program_id,
            depth: 0,
            compute_units_used: 0,
            compute_unit_limit: cu_limit,
            logs: vec![format!("Program {} invoke [1]", instruction.program_id)],
            caller_signers: top_signers,
            caller_writables: top_writables,
        };

        match entry(&mut ctx, &instruction.accounts, &instruction.data) {
            Ok(()) => {
                ctx.logs
                    .push(format!("Program {} success", instruction.program_id));
                Ok((ctx.compute_units_used, ctx.logs))
            }
            Err(err) => {
                self.bank.accounts = snapshot;
                Err(err)
            }
        }
    }
}
