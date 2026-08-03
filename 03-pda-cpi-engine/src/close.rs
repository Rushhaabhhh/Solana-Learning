//! Account closing and simulator tombstone checks.
use accounts_runtime::{Account, RuntimeError};
use core_primitives::Pubkey;
use std::collections::HashMap;

/// Tombstone marker used by this simulator's account loader.
pub const CLOSED_ACCOUNT_DISCRIMINATOR: [u8; 8] = [255u8; 8];

pub fn close_account_safely(
    accounts: &mut HashMap<Pubkey, Account>,
    caller_program_id: Pubkey,
    closing_key: Pubkey,
    destination_key: Pubkey,
) -> Result<u64, RuntimeError> {
    if closing_key == destination_key {
        return Err(RuntimeError::Custom(
            "Cannot close an account to itself".into(),
        ));
    }

    let existing_destination = accounts.get(&destination_key).map_or(0, |acc| acc.lamports);
    let (drained, destination_balance) = {
        let closing = accounts
            .get_mut(&closing_key)
            .ok_or(RuntimeError::AccountNotFound(closing_key))?;
        if closing.owner != caller_program_id {
            return Err(RuntimeError::IncorrectProgramOwner {
                pubkey: closing_key,
                expected: caller_program_id,
                actual: closing.owner,
            });
        }

        let lamports = closing.lamports;
        let destination_balance = existing_destination
            .checked_add(lamports)
            .ok_or(RuntimeError::ArithmeticOverflow)?;
        closing.lamports = 0;
        closing.data.fill(0);
        if closing.data.len() >= 8 {
            closing.data[..8].copy_from_slice(&CLOSED_ACCOUNT_DISCRIMINATOR);
        }
        closing.owner = Pubkey::SYSTEM_PROGRAM_ID;
        (lamports, destination_balance)
    };

    let dest = accounts
        .entry(destination_key)
        .or_insert_with(|| Account::new(0, 0, Pubkey::SYSTEM_PROGRAM_ID));
    dest.lamports = destination_balance;

    Ok(drained)
}
