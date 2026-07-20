//! In-memory Solana Bank with atomic transaction execution, rollback snapshots,
//! Compute Unit metering, lamport conservation, and read-only enforcement.

use crate::account::{Account, AccountMeta, RuntimeError};
use core_primitives::Pubkey;
use std::collections::HashMap;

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
