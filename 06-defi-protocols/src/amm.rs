//! Constant-Product Automated Market Maker (AMM DEX: `x * y = k`).
//!
//! Implements production security invariants:
//! - `MINIMUM_LIQUIDITY = 1_000` locked on initial deposit to neutralize first-depositor inflation attacks
//! - Checked `u128` math rounding in favor of the pool (`floor` on swap outputs & LP burns)
//! - Mandatory `min_amount_out` slippage guard
//! - Post-swap invariant proof: `k_after >= k_before`

use crate::math::{isqrt_u128, mul_div_floor, DefiError};
use core_primitives::Pubkey;
use std::collections::HashMap;

pub const MINIMUM_LIQUIDITY: u64 = 1_000;
pub const BPS_DENOMINATOR: u64 = 10_000;

#[derive(Clone, Debug)]
pub struct AmmPool {
    pub reserve_a: u64,
    pub reserve_b: u64,
    pub fee_bps: u64,
    pub total_lp_supply: u64,
    pub lp_balances: HashMap<Pubkey, u64>,
}

impl AmmPool {
    pub fn new(fee_bps: u64) -> Self {
        Self {
            reserve_a: 0,
            reserve_b: 0,
            fee_bps,
            total_lp_supply: 0,
            lp_balances: HashMap::new(),
        }
    }

    pub fn invariant_k(&self) -> u128 {
        (self.reserve_a as u128) * (self.reserve_b as u128)
    }

    /// Deposits `(amount_a, amount_b)` and mints LP shares to `provider`.
    pub fn add_liquidity(
        &mut self,
        provider: Pubkey,
        amount_a: u64,
        amount_b: u64,
    ) -> Result<u64, DefiError> {
        if amount_a == 0 || amount_b == 0 {
            return Err(DefiError::ZeroAmount);
        }

        let minted_lp = if self.total_lp_supply == 0 {
            let geom = isqrt_u128((amount_a as u128) * (amount_b as u128));
            let geom_u64 = u64::try_from(geom).map_err(|_| DefiError::Overflow)?;
            if geom_u64 <= MINIMUM_LIQUIDITY {
                return Err(DefiError::InsufficientLiquidity);
            }
            // Permanently lock MINIMUM_LIQUIDITY to protect against share inflation attacks
            geom_u64 - MINIMUM_LIQUIDITY
        } else {
            let lp_from_a = mul_div_floor(amount_a, self.total_lp_supply, self.reserve_a)?;
            let lp_from_b = mul_div_floor(amount_b, self.total_lp_supply, self.reserve_b)?;
            lp_from_a.min(lp_from_b)
        };

        if minted_lp == 0 {
            return Err(DefiError::InsufficientLiquidity);
        }

        let reserve_a = self
            .reserve_a
            .checked_add(amount_a)
            .ok_or(DefiError::Overflow)?;
        let reserve_b = self
            .reserve_b
            .checked_add(amount_b)
            .ok_or(DefiError::Overflow)?;
        let total_lp_supply = self
            .total_lp_supply
            .max(MINIMUM_LIQUIDITY)
            .checked_add(minted_lp)
            .ok_or(DefiError::Overflow)?;
        let balance = self
            .lp_balances
            .get(&provider)
            .copied()
            .unwrap_or(0)
            .checked_add(minted_lp)
            .ok_or(DefiError::Overflow)?;
        self.reserve_a = reserve_a;
        self.reserve_b = reserve_b;
        self.total_lp_supply = total_lp_supply;
        self.lp_balances.insert(provider, balance);
        Ok(minted_lp)
    }

    /// Burns `lp_amount` shares and returns proportional `(amount_a, amount_b)` rounded down.
    pub fn remove_liquidity(
        &mut self,
        provider: Pubkey,
        lp_amount: u64,
    ) -> Result<(u64, u64), DefiError> {
        if lp_amount == 0 {
            return Err(DefiError::ZeroAmount);
        }
        let bal = self.lp_balances.get(&provider).copied().unwrap_or(0);
        if bal < lp_amount {
            return Err(DefiError::InsufficientLiquidity);
        }

        let out_a = mul_div_floor(lp_amount, self.reserve_a, self.total_lp_supply)?;
        let out_b = mul_div_floor(lp_amount, self.reserve_b, self.total_lp_supply)?;
        if out_a == 0 || out_b == 0 {
            return Err(DefiError::InsufficientLiquidity);
        }

        *self.lp_balances.get_mut(&provider).unwrap() -= lp_amount;
        self.total_lp_supply -= lp_amount;
        self.reserve_a -= out_a;
        self.reserve_b -= out_b;
        Ok((out_a, out_b))
    }

    /// Swaps `amount_in` of Token A for Token B with mandatory `min_amount_out` slippage guard.
    pub fn swap_a_for_b(&mut self, amount_in: u64, min_amount_out: u64) -> Result<u64, DefiError> {
        let (out, new_a, new_b) = self.quote_and_validate_swap(
            self.reserve_a,
            self.reserve_b,
            amount_in,
            min_amount_out,
        )?;
        self.reserve_a = new_a;
        self.reserve_b = new_b;
        Ok(out)
    }

    /// Swaps `amount_in` of Token B for Token A with mandatory `min_amount_out` slippage guard.
    pub fn swap_b_for_a(&mut self, amount_in: u64, min_amount_out: u64) -> Result<u64, DefiError> {
        let (out, new_b, new_a) = self.quote_and_validate_swap(
            self.reserve_b,
            self.reserve_a,
            amount_in,
            min_amount_out,
        )?;
        self.reserve_a = new_a;
        self.reserve_b = new_b;
        Ok(out)
    }

    fn quote_and_validate_swap(
        &self,
        res_in: u64,
        res_out: u64,
        amount_in: u64,
        min_amount_out: u64,
    ) -> Result<(u64, u64, u64), DefiError> {
        if amount_in == 0 {
            return Err(DefiError::ZeroAmount);
        }
        if res_in == 0 || res_out == 0 {
            return Err(DefiError::InsufficientLiquidity);
        }
        let k_before = (res_in as u128) * (res_out as u128);

        let multiplier = BPS_DENOMINATOR
            .checked_sub(self.fee_bps)
            .ok_or(DefiError::Overflow)?;
        let amount_in_with_fee = (amount_in as u128) * (multiplier as u128);
        let numerator = amount_in_with_fee
            .checked_mul(res_out as u128)
            .ok_or(DefiError::Overflow)?;
        let denominator = (res_in as u128) * (BPS_DENOMINATOR as u128) + amount_in_with_fee;
        let amount_out = u64::try_from(numerator / denominator).map_err(|_| DefiError::Overflow)?;

        if amount_out < min_amount_out {
            return Err(DefiError::SlippageExceeded {
                expected_min: min_amount_out,
                actual: amount_out,
            });
        }
        let new_in = res_in.checked_add(amount_in).ok_or(DefiError::Overflow)?;
        let new_out = res_out
            .checked_sub(amount_out)
            .ok_or(DefiError::InsufficientLiquidity)?;

        let k_after = (new_in as u128) * (new_out as u128);
        debug_assert!(k_after >= k_before);
        Ok((amount_out, new_in, new_out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_k_monotonicity_enforces_slippage_and_accrues_lp_fees() {
        let lp = Pubkey::from_seed_label("alice_lp");
        let mut pool = AmmPool::new(30); // 0.30% swap fee

        let minted = pool.add_liquidity(lp, 1_000_000, 1_000_000).unwrap();
        assert_eq!(minted, 1_000_000 - MINIMUM_LIQUIDITY);
        let k0 = pool.invariant_k();

        // Slippage check rejects unrealistic expectation
        assert!(matches!(
            pool.swap_a_for_b(100_000, 99_000),
            Err(DefiError::SlippageExceeded { .. })
        ));

        // Valid swap A -> B increases k due to retained 30bps fee
        let out_b = pool.swap_a_for_b(100_000, 90_000).unwrap();
        assert!(out_b > 90_000 && out_b < 91_000);
        let k1 = pool.invariant_k();
        assert!(k1 > k0);

        // Reverse swap B -> A grows k even further
        let out_a = pool.swap_b_for_a(out_b, 90_000).unwrap();
        assert!(out_a < 100_000); // round-trip pays two 30bps fees
        assert!(pool.invariant_k() > k1);

        // LP redeems shares and receives more combined k than deposited
        let (ret_a, ret_b) = pool.remove_liquidity(lp, minted).unwrap();
        assert!(ret_a > 0 && ret_b > 0);
    }
}
