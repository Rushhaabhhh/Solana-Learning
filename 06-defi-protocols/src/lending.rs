//! Over-Collateralized Lending Pool with Kinked Interest-Rate Model, Health Factor & Liquidations.

use crate::math::DefiError;
use core_primitives::Pubkey;
use std::collections::HashMap;

pub const BPS: u64 = 10_000;

#[derive(Clone, Debug, Default)]
pub struct UserPosition {
    /// Collateral units (e.g., SOL scaled by 1e6).
    pub collateral_amount: u64,
    /// Borrowed debt units (e.g., USDC scaled by 1e6).
    pub debt_amount: u64,
}

#[derive(Clone, Debug)]
pub struct LendingPool {
    /// Maximum initial Loan-To-Value in bps (e.g., `7_500` = 75%).
    pub max_ltv_bps: u64,
    /// Liquidation threshold in bps (e.g., `8_000` = 80%).
    pub liquidation_threshold_bps: u64,
    /// Liquidator bonus in bps (e.g., `500` = 5% discount on seized collateral).
    pub liquidation_bonus_bps: u64,
    pub total_deposits: u64,
    pub total_borrows: u64,
    pub positions: HashMap<Pubkey, UserPosition>,
}

impl LendingPool {
    pub fn new(
        max_ltv_bps: u64,
        liquidation_threshold_bps: u64,
        liquidation_bonus_bps: u64,
        initial_liquidity: u64,
    ) -> Self {
        Self {
            max_ltv_bps,
            liquidation_threshold_bps,
            liquidation_bonus_bps,
            total_deposits: initial_liquidity,
            total_borrows: 0,
            positions: HashMap::new(),
        }
    }

    /// Kinked borrow APR in basis points:
    /// - Base rate: `200` bps (2%)
    /// - Optimal utilization kink: `8_000` bps (80%)
    /// - Below kink: linearly rises up to `+800` bps (10% total)
    /// - Above kink: steep penalty slope up to `+5_000` bps (60% total)
    pub fn borrow_apr_bps(&self) -> u64 {
        if self.total_deposits == 0 {
            return 200;
        }
        let util_bps = ((self.total_borrows as u128) * (BPS as u128)
            / (self.total_deposits as u128))
            .min(BPS as u128) as u64;
        let kink = 8_000u64;
        if util_bps <= kink {
            200 + (util_bps * 800) / kink
        } else {
            let excess = util_bps - kink;
            1_000 + (excess * 5_000) / (BPS - kink)
        }
    }

    pub fn deposit_collateral(&mut self, user: Pubkey, amount: u64) -> Result<(), DefiError> {
        if amount == 0 {
            return Err(DefiError::ZeroAmount);
        }
        let pos = self.positions.entry(user).or_default();
        pos.collateral_amount = pos
            .collateral_amount
            .checked_add(amount)
            .ok_or(DefiError::Overflow)?;
        Ok(())
    }
}
