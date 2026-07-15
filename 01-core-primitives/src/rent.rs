//! Solana Rent-Exemption Storage Economics.
//!
//! Mainnet parameters:
//! - Account storage overhead: `128` bytes (pubkey, lamports, owner, executable, rent_epoch metadata)
//! - `LAMPORTS_PER_BYTE_YEAR`: `3_480` lamports
//! - `EXEMPTION_THRESHOLD_YEARS`: `2` years

pub const ACCOUNT_STORAGE_OVERHEAD: usize = 128;
pub const LAMPORTS_PER_BYTE_YEAR: u64 = 3_480;
pub const EXEMPTION_THRESHOLD_YEARS: u64 = 2;

/// Minimum lamport balance required for an account holding `data_len` bytes to be rent-exempt.
pub const fn minimum_balance_for_rent_exemption(data_len: usize) -> u64 {
    ((ACCOUNT_STORAGE_OVERHEAD + data_len) as u64)
        * LAMPORTS_PER_BYTE_YEAR
        * EXEMPTION_THRESHOLD_YEARS
}

/// Additional lamports required (or refundable if negative) when resizing an account via `realloc`.
pub const fn rent_delta_for_realloc(old_len: usize, new_len: usize) -> i64 {
    minimum_balance_for_rent_exemption(new_len) as i64
        - minimum_balance_for_rent_exemption(old_len) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_solana_mainnet_rent_exemption_values() {
        // 0-byte system account: 128 * 3480 * 2 = 890,880 lamports (~0.00089 SOL)
        assert_eq!(minimum_balance_for_rent_exemption(0), 890_880);
        // 165-byte SPL Token Account: (128 + 165) * 3480 * 2 = 2,039,280 lamports (~0.00204 SOL)
        assert_eq!(minimum_balance_for_rent_exemption(165), 2_039_280);
        assert_eq!(rent_delta_for_realloc(100, 110), 69_600);
        assert_eq!(rent_delta_for_realloc(110, 100), -69_600);
    }
}
