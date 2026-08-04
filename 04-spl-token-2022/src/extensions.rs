//! SPL Token-2022 Extension Configurations & Exact Math.

use core_primitives::borsh::{BorshDeserialize, BorshError, BorshSerialize};
use core_primitives::Pubkey;

pub const MAX_FEE_BASIS_POINTS: u16 = 10_000;
pub const SECONDS_PER_YEAR: f64 = 31_556_736.0; // SPL Token-2022 exact average Gregorian year

/// Token-2022 Transfer Fee Extension.
///
/// Withholds `ceil(amount * fee_basis_points / 10_000)` capped at `maximum_fee` on the
/// recipient's token account during `TransferChecked`. Ceiling rounding prevents attackers
/// from avoiding protocol fees by splitting transfers into 1-unit dust transactions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferFeeConfig {
    pub fee_basis_points: u16,
    pub maximum_fee: u64,
    pub withdraw_withheld_authority: Option<Pubkey>,
}

impl TransferFeeConfig {
    pub fn new(
        fee_basis_points: u16,
        maximum_fee: u64,
        withdraw_withheld_authority: Option<Pubkey>,
    ) -> Result<Self, &'static str> {
        if fee_basis_points > MAX_FEE_BASIS_POINTS {
            return Err("fee_basis_points cannot exceed 10_000 (100%)");
        }
        Ok(Self {
            fee_basis_points,
            maximum_fee,
            withdraw_withheld_authority,
        })
    }

    /// Exact Token-2022 ceiling-rounded transfer fee calculation.
    pub fn calculate_fee(&self, pre_fee_amount: u64) -> u64 {
        if self.fee_basis_points == 0 || pre_fee_amount == 0 {
            return 0;
        }
        let numerator = (pre_fee_amount as u128) * (self.fee_basis_points as u128);
        let raw_fee = numerator.div_ceil(MAX_FEE_BASIS_POINTS as u128);
        let capped = raw_fee.min(self.maximum_fee as u128);
        capped.min(pre_fee_amount as u128) as u64
    }
}

impl BorshSerialize for TransferFeeConfig {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        self.fee_basis_points.serialize_into(out);
        self.maximum_fee.serialize_into(out);
        self.withdraw_withheld_authority.serialize_into(out);
    }
}

impl BorshDeserialize for TransferFeeConfig {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(Self {
            fee_basis_points: u16::deserialize_from(input)?,
            maximum_fee: u64::deserialize_from(input)?,
            withdraw_withheld_authority: Option::<Pubkey>::deserialize_from(input)?,
        })
    }
}

/// Token-2022 Interest-Bearing Mint Extension.
///
/// Continuously compounds display balances via `ui_amount = raw_amount * exp(r * dt / SECONDS_PER_YEAR)`
/// without ever mutating individual user token accounts on-chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterestBearingConfig {
    /// Annual interest rate in basis points (e.g., `500` = 5.00% APY, negative rates supported).
    pub rate_bps: i16,
    pub initialization_timestamp: i64,
}

impl InterestBearingConfig {
    pub fn amount_to_ui_amount(
        &self,
        raw_amount: u64,
        decimals: u8,
        current_timestamp: i64,
    ) -> f64 {
        let elapsed = (current_timestamp - self.initialization_timestamp).max(0) as f64;
        let rate = (self.rate_bps as f64) / 10_000.0;
        let scale = (rate * elapsed / SECONDS_PER_YEAR).exp();
        let base_ui = (raw_amount as f64) / 10f64.powi(decimals as i32);
        base_ui * scale
    }
}

impl BorshSerialize for InterestBearingConfig {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        (self.rate_bps as u16).serialize_into(out);
        self.initialization_timestamp.serialize_into(out);
    }
}

impl BorshDeserialize for InterestBearingConfig {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        let rate_raw = u16::deserialize_from(input)? as i16;
        let initialization_timestamp = i64::deserialize_from(input)?;
        Ok(Self {
            rate_bps: rate_raw,
            initialization_timestamp,
        })
    }
}
