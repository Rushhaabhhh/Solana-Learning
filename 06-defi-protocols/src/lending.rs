//! Over-Collateralized Lending Pool with Kinked Interest-Rate Model, Health Factor & Liquidations.

use crate::math::{mul_div_ceil, mul_div_floor, DefiError};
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

    /// Computes Health Factor in basis points (`10_000` = HF 1.00).
    /// `collateral_price_usd_e6` is USD price of 1 collateral unit scaled by `1e6`.
    pub fn health_factor_bps(&self, user: &Pubkey, collateral_price_usd_e6: u64) -> u64 {
        let Some(pos) = self.positions.get(user) else {
            return u64::MAX;
        };
        if pos.debt_amount == 0 {
            return u64::MAX;
        }
        let coll_val =
            (pos.collateral_amount as u128) * (collateral_price_usd_e6 as u128) / 1_000_000;
        let hf = coll_val.saturating_mul(self.liquidation_threshold_bps as u128)
            / (pos.debt_amount as u128);
        hf.min(u64::MAX as u128) as u64
    }

    pub fn borrow(
        &mut self,
        user: Pubkey,
        borrow_amount: u64,
        collateral_price_usd_e6: u64,
    ) -> Result<(), DefiError> {
        if borrow_amount == 0 {
            return Err(DefiError::ZeroAmount);
        }
        let total_borrows = self
            .total_borrows
            .checked_add(borrow_amount)
            .ok_or(DefiError::Overflow)?;
        if total_borrows > self.total_deposits {
            return Err(DefiError::InsufficientLiquidity);
        }

        let pos = self.positions.get(&user).ok_or(DefiError::NotFound)?;
        let coll_val = mul_div_floor(pos.collateral_amount, collateral_price_usd_e6, 1_000_000)?;
        let max_borrow = mul_div_floor(coll_val, self.max_ltv_bps, BPS)?;
        let next_debt = pos
            .debt_amount
            .checked_add(borrow_amount)
            .ok_or(DefiError::Overflow)?;

        if next_debt > max_borrow {
            let hf_bps = if next_debt > 0 {
                mul_div_floor(
                    mul_div_floor(coll_val, self.liquidation_threshold_bps, BPS)?,
                    BPS,
                    next_debt,
                )?
            } else {
                u64::MAX
            };
            return Err(DefiError::HealthFactorTooLow { hf_bps });
        }

        self.positions.get_mut(&user).unwrap().debt_amount = next_debt;
        self.total_borrows = total_borrows;
        Ok(())
    }

    /// Permissionless liquidation: repays `repay_amount` of an unhealthy borrower's debt
    /// and returns the amount of collateral seized (including the liquidation bonus).
    pub fn liquidate(
        &mut self,
        borrower: Pubkey,
        repay_amount: u64,
        collateral_price_usd_e6: u64,
    ) -> Result<u64, DefiError> {
        if repay_amount == 0 {
            return Err(DefiError::ZeroAmount);
        }
        let hf = self.health_factor_bps(&borrower, collateral_price_usd_e6);
        if hf >= BPS {
            return Err(DefiError::PositionHealthy { hf_bps: hf });
        }

        let pos = self
            .positions
            .get_mut(&borrower)
            .ok_or(DefiError::NotFound)?;
        let actual_repay = repay_amount.min(pos.debt_amount);
        // Collateral seized = ceil(actual_repay * (1 + bonus) * 1e6 / price)
        let repay_with_bonus = mul_div_ceil(actual_repay, BPS + self.liquidation_bonus_bps, BPS)?;
        let seize_coll = mul_div_ceil(repay_with_bonus, 1_000_000, collateral_price_usd_e6)?
            .min(pos.collateral_amount);

        pos.debt_amount -= actual_repay;
        pos.collateral_amount -= seize_coll;
        self.total_borrows -= actual_repay;
        Ok(seize_coll)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_ltv_kinked_apr_and_executes_liquidation_on_price_drop() {
        let alice = Pubkey::from_seed_label("alice");
        // 75% max LTV, 80% liquidation threshold, 5% liquidation bonus, $100,000 liquidity
        let mut pool = LendingPool::new(7_500, 8_000, 500, 100_000);

        // Alice deposits 100 SOL @ $100/SOL = $10,000 collateral
        pool.deposit_collateral(alice, 100).unwrap();

        // Borrowing $8,000 (>75% LTV) fails; borrowing $7,000 succeeds
        assert!(matches!(
            pool.borrow(alice, 8_000, 100_000_000),
            Err(DefiError::HealthFactorTooLow { .. })
        ));
        pool.borrow(alice, 7_000, 100_000_000).unwrap();
        // HF at $100: (10,000 * 0.80) / 7,000 = 1.1428 -> 11,428 bps (healthy)
        assert!(pool.health_factor_bps(&alice, 100_000_000) > BPS);
        assert!(matches!(
            pool.liquidate(alice, 1_000, 100_000_000),
            Err(DefiError::PositionHealthy { .. })
        ));

        // SOL crashes to $80 -> collateral = $8,000 -> weighted = $6,400 < $7,000 debt (HF < 1.0!)
        assert!(pool.health_factor_bps(&alice, 80_000_000) < BPS);
        let seized = pool.liquidate(alice, 1_600, 80_000_000).unwrap();
        // $1,600 * 1.05 = $1,680 / $80 = 21 SOL seized
        assert_eq!(seized, 21);
        assert_eq!(pool.positions[&alice].collateral_amount, 79);
        assert_eq!(pool.positions[&alice].debt_amount, 5_400);

        // Verify kinked interest rate spikes above 80% utilization
        pool.total_borrows = 50_000; // 50% util -> 700 bps (7%)
        let low_apr = pool.borrow_apr_bps();
        pool.total_borrows = 90_000; // 90% util -> 3,500 bps (35%)
        let high_apr = pool.borrow_apr_bps();
        assert_eq!(low_apr, 700);
        assert_eq!(high_apr, 3_500);
    }
}
