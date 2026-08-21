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
    InvalidReallocation,
    AccountAlreadyExists(Pubkey),
    ArithmeticOverflow,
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

pub fn initialize_anchor_account<T: AnchorAccount>(
    store: &mut AccountStore,
    program: Pubkey,
    key: Pubkey,
    payer: Pubkey,
    value: &T,
) -> Result<(), AnchorError> {
    if store.contains_key(&key) {
        return Err(AnchorError::AccountAlreadyExists(key));
    }
    let mut account = Account::new(0, 0, program);
    save_anchor_account(value, &mut account);
    let required = core_primitives::rent::minimum_balance_for_rent_exemption(account.data.len());
    let payer_account = store
        .get_mut(&payer)
        .ok_or(AnchorError::AccountNotFound(payer))?;
    payer_account.lamports = payer_account.lamports.checked_sub(required).ok_or(
        AnchorError::InsufficientPayerFunds {
            needed: required,
            available: payer_account.lamports,
        },
    )?;
    account.lamports = required;
    store.insert(key, account);
    Ok(())
}

pub fn realloc_account(
    store: &mut AccountStore,
    program_id: &Pubkey,
    target_key: &Pubkey,
    payer_key: &Pubkey,
    new_len: usize,
    _zero_init: bool,
) -> Result<i64, AnchorError> {
    use core_primitives::rent::minimum_balance_for_rent_exemption;
    if target_key == payer_key || new_len > 10 * 1024 * 1024 {
        return Err(AnchorError::InvalidReallocation);
    }
    let target = store
        .get(target_key)
        .ok_or(AnchorError::AccountNotFound(*target_key))?;
    if target.owner != *program_id {
        return Err(AnchorError::AccountOwnedByWrongProgram {
            expected: *program_id,
            actual: target.owner,
        });
    }
    let payer = store
        .get(payer_key)
        .ok_or(AnchorError::AccountNotFound(*payer_key))?;
    let min_new = minimum_balance_for_rent_exemption(new_len);
    let min_old = minimum_balance_for_rent_exemption(target.data.len());
    let (target_lamports, payer_lamports, delta) = if min_new > target.lamports {
        let needed = min_new - target.lamports;
        let remaining =
            payer
                .lamports
                .checked_sub(needed)
                .ok_or(AnchorError::InsufficientPayerFunds {
                    needed,
                    available: payer.lamports,
                })?;
        (
            min_new,
            remaining,
            i64::try_from(needed).map_err(|_| AnchorError::ArithmeticOverflow)?,
        )
    } else {
        let refund = min_old
            .saturating_sub(min_new)
            .min(target.lamports - min_new);
        let total = payer
            .lamports
            .checked_add(refund)
            .ok_or(AnchorError::ArithmeticOverflow)?;
        (
            target.lamports - refund,
            total,
            -i64::try_from(refund).map_err(|_| AnchorError::ArithmeticOverflow)?,
        )
    };
    let target = store.get_mut(target_key).expect("validated account");
    target.data.resize(new_len, 0);
    target.lamports = target_lamports;
    store.get_mut(payer_key).expect("validated payer").lamports = payer_lamports;
    Ok(delta)
}

pub fn close_anchor_account(
    store: &mut AccountStore,
    program: Pubkey,
    key: Pubkey,
    beneficiary: Pubkey,
) -> Result<u64, accounts_runtime::RuntimeError> {
    pda_cpi_engine::close_account_safely(store, program, key, beneficiary)
}

/// Models Anchor's `#[account(has_one = <field>)]` constraint.
pub fn validate_has_one(
    stored_key: &Pubkey,
    provided_key: &Pubkey,
    field: &'static str,
) -> Result<(), AnchorError> {
    if stored_key != provided_key {
        return Err(AnchorError::ConstraintHasOne { field });
    }
    Ok(())
}

/// Models Anchor's `#[account(seeds = [...], bump = ...)]` canonical PDA check.
pub fn validate_pda_constraint(
    account_key: &Pubkey,
    seeds: &[&[u8]],
    bump: u8,
    program_id: &Pubkey,
) -> Result<(), AnchorError> {
    pda_cpi_engine::verify_canonical_pda(account_key, seeds, bump, program_id)
        .map_err(|e| AnchorError::ConstraintSeeds(format!("{e:?}")))
}

impl AnchorError {
    /// Stable fixture codes for this example's account boundary.
    pub const fn code(&self) -> u32 {
        match self {
            Self::AccountNotFound(_) => 6000,
            Self::AccountOwnedByWrongProgram { .. } => 6001,
            Self::AccountDataTooSmall => 6002,
            Self::AccountClosed => 6003,
            Self::AccountDiscriminatorMismatch { .. } => 6004,
            Self::ConstraintHasOne { .. } => 6005,
            Self::ConstraintSeeds(_) => 6006,
            Self::InsufficientPayerFunds { .. } => 6007,
            Self::Deserialization(_) => 6008,
            Self::AccountAlreadyExists(_) => 6009,
            Self::InvalidReallocation => 6010,
            Self::ArithmeticOverflow => 6011,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initialized_vault_loads_and_checks_keys() {
        let program = Pubkey::from_seed_label("anchor model");
        let user = Pubkey::from_seed_label("user");
        let (key, bump) =
            pda_cpi_engine::find_program_address(&[b"vault", &user.0], &program).unwrap();
        let mut store = AccountStore::new();
        store.insert(user, Account::new(10_000_000, 0, Pubkey::SYSTEM_PROGRAM_ID));
        let vault = UserVault {
            authority: user,
            balance: 7,
            bump,
            memo: "demo".into(),
        };
        initialize_anchor_account(&mut store, program, key, user, &vault).unwrap();
        let restored = load_anchor_account::<UserVault>(&store[&key], &program).unwrap();
        assert_eq!(restored, vault);
        validate_has_one(&restored.authority, &user, "authority").unwrap();
        validate_pda_constraint(&key, &[b"vault", &user.0], bump, &program).unwrap();
        assert_eq!(
            AnchorError::ConstraintHasOne { field: "authority" }.code(),
            6005
        );
    }
}
