//! 32-byte Solana `Pubkey` and Lamport / SOL denomination utilities.

use crate::base58;
use std::fmt;

pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

/// 32-byte Solana Public Key / Account Address (Base58 display).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Pubkey(pub [u8; 32]);

impl Pubkey {
    pub const SYSTEM_PROGRAM_ID: Pubkey = Pubkey([0u8; 32]);

    pub const fn new_from_array(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Stable test address derived from a fixture label.
    pub fn from_seed_label(label: &str) -> Self {
        Self(crate::sha256::sha256(label.as_bytes()))
    }

    pub fn to_bytes(self) -> [u8; 32] {
        self.0
    }

    pub fn to_base58(self) -> String {
        base58::encode(&self.0)
    }

    pub fn from_base58(encoded: &str) -> Result<Self, &'static str> {
        let bytes = base58::decode(encoded)?;
        if bytes.len() != 32 {
            return Err("Base58 pubkey must decode to exactly 32 bytes");
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        Ok(Self(arr))
    }
}

impl fmt::Display for Pubkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_base58())
    }
}

impl fmt::Debug for Pubkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Pubkey({self})")
    }
}

pub fn sol_to_lamports(sol: f64) -> Result<u64, &'static str> {
    if !sol.is_finite() || sol < 0.0 {
        return Err("SOL amount must be finite and non-negative");
    }
    let rounded = (sol * LAMPORTS_PER_SOL as f64).round();
    if rounded >= u64::MAX as f64 {
        return Err("SOL amount exceeds the representable lamport range");
    }
    Ok(rounded as u64)
}

pub fn lamports_to_sol(lamports: u64) -> f64 {
    lamports as f64 / LAMPORTS_PER_SOL as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_program_encodes_to_32_ones_in_base58() {
        assert_eq!(
            Pubkey::SYSTEM_PROGRAM_ID.to_base58(),
            "11111111111111111111111111111111"
        );
        let round_trip = Pubkey::from_base58("11111111111111111111111111111111").unwrap();
        assert_eq!(round_trip, Pubkey::SYSTEM_PROGRAM_ID);
    }

    #[test]
    fn converts_sol_and_lamports_accurately() {
        assert_eq!(sol_to_lamports(1.5).unwrap(), 1_500_000_000);
        assert_eq!(lamports_to_sol(500_000_000), 0.5);
        assert!(sol_to_lamports(-1.0).is_err());
        assert!(sol_to_lamports(f64::MAX).is_err());
    }
}
