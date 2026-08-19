//! Anchor-equivalent Account Validation Pipeline (`owner`, 8-byte discriminator, `has_one`,
//! canonical `seeds`/`bump`, and `realloc` with exact rent-delta transfers).

use accounts_runtime::Account;
use core_primitives::borsh::{BorshDeserialize, BorshError, BorshSerialize};
use core_primitives::sha256::anchor_account_discriminator;
use core_primitives::Pubkey;
use pda_cpi_engine::CLOSED_ACCOUNT_DISCRIMINATOR;
use std::collections::HashMap;

pub type AccountStore = HashMap<Pubkey, Account>;

#[derive(Debug, PartialEq, Eq)]
pub enum AnchorError {
    AccountNotFound(Pubkey),
    AccountOwnedByWrongProgram { expected: Pubkey, actual: Pubkey },
    AccountDataTooSmall,
    AccountClosed,
    AccountDiscriminatorMismatch { expected: [u8; 8], actual: [u8; 8] },
    ConstraintHasOne { field: &'static str },
    ConstraintSeeds(String),
    InsufficientPayerFunds { needed: u64, available: u64 },
    Deserialization(BorshError),
}

/// Trait mirrored after Anchor's `#[account]` macro.
pub trait AnchorAccount: BorshSerialize + BorshDeserialize {
    const ACCOUNT_NAME: &'static str;

    fn discriminator() -> [u8; 8] {
        anchor_account_discriminator(Self::ACCOUNT_NAME)
    }
}

/// Loads and validates an Anchor-formatted account:
/// 1. Owner == `expected_program_id`
/// 2. At least 8 bytes present
/// 3. Discriminator != `CLOSED_ACCOUNT_DISCRIMINATOR` (`[255; 8]`)
/// 4. Discriminator == `sha256("account:<Name>")[..8]`
/// 5. Borsh deserializes the remaining payload cleanly
pub fn load_anchor_account<T: AnchorAccount>(
    account: &Account,
    expected_program_id: &Pubkey,
) -> Result<T, AnchorError> {
    if account.owner != *expected_program_id {
        return Err(AnchorError::AccountOwnedByWrongProgram {
            expected: *expected_program_id,
            actual: account.owner,
        });
    }
    if account.data.len() < 8 {
        return Err(AnchorError::AccountDataTooSmall);
    }
    let mut disc = [0u8; 8];
    disc.copy_from_slice(&account.data[..8]);
    if disc == CLOSED_ACCOUNT_DISCRIMINATOR {
        return Err(AnchorError::AccountClosed);
    }
    let expected = T::discriminator();
    if disc != expected {
        return Err(AnchorError::AccountDiscriminatorMismatch {
            expected,
            actual: disc,
        });
    }
    let mut payload = &account.data[8..];
    T::deserialize_from(&mut payload).map_err(AnchorError::Deserialization)
}

/// Serializes `T` with its 8-byte Anchor discriminator prefix into `account.data`.
pub fn save_anchor_account<T: AnchorAccount>(value: &T, account: &mut Account) {
    let mut buf = Vec::with_capacity(8 + 64);
    buf.extend_from_slice(&T::discriminator());
    value.serialize_into(&mut buf);
    account.data = buf;
}

/// Example Anchor `#[account]` struct representing a user vault with dynamic memo text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserVault {
    pub authority: Pubkey,
    pub balance: u64,
    pub bump: u8,
    pub memo: String,
}

impl AnchorAccount for UserVault {
    const ACCOUNT_NAME: &'static str = "UserVault";
}

impl BorshSerialize for UserVault {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        self.authority.serialize_into(out);
        self.balance.serialize_into(out);
        self.bump.serialize_into(out);
        self.memo.serialize_into(out);
    }
}

impl BorshDeserialize for UserVault {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(Self {
            authority: Pubkey::deserialize_from(input)?,
            balance: u64::deserialize_from(input)?,
            bump: u8::deserialize_from(input)?,
            memo: String::deserialize_from(input)?,
        })
    }
}
