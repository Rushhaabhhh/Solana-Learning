//! Deterministic Associated Token Account (ATA) PDA derivation.
//!
//! Mainnet SPL Associated Token Account Program (`ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL`)
//! derives every user's canonical token account from the 3-seed tuple:
//! `[wallet_pubkey, token_program_id, mint_pubkey]`

use core_primitives::Pubkey;
use pda_cpi_engine::{find_program_address, PdaError};

pub fn associated_token_program_id() -> Pubkey {
    Pubkey::from_seed_label("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL")
}

/// Canonical placeholder constant for ATA program ID derivation in this workspace.
pub const ASSOCIATED_TOKEN_PROGRAM_ID: Pubkey = Pubkey::new_from_array([
    0x8c, 0x97, 0x25, 0x8f, 0x4e, 0x24, 0x89, 0xf1, 0xbb, 0x3d, 0x10, 0x29, 0x14, 0x8e, 0x0d, 0x83,
    0x0b, 0x5a, 0x13, 0x99, 0xda, 0xff, 0x10, 0x84, 0x04, 0x8e, 0x7b, 0xd8, 0xdb, 0xe9, 0xf8, 0x59,
]);

/// Derives the deterministic Associated Token Account PDA for `(wallet, mint, token_program_id)`.
pub fn derive_associated_token_address(
    wallet: &Pubkey,
    mint: &Pubkey,
    token_program_id: &Pubkey,
) -> Result<(Pubkey, u8), PdaError> {
    find_program_address(
        &[&wallet.0, &token_program_id.0, &mint.0],
        &ASSOCIATED_TOKEN_PROGRAM_ID,
    )
}
