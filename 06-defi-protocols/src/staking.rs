//! $O(1)$ Synthetix-Style Staking Reward Accumulator.
//!
//! Distributes continuous per-second token rewards across an arbitrary number of stakers
//! in constant Compute Units (no loops over user accounts!).

use crate::math::DefiError;
use core_primitives::Pubkey;
use std::collections::HashMap;

pub const REWARD_SCALE: u128 = 1_000_000_000_000_000_000; // 1e18 fixed-point precision

#[derive(Clone, Debug, Default)]
pub struct StakerAccount {
    pub staked: u64,
    pub reward_per_token_paid: u128,
    pub pending_rewards: u64,
}

#[derive(Clone, Debug)]
pub struct StakingPool {
    pub reward_rate_per_sec: u64,
    pub last_update_ts: i64,
    pub reward_per_token_stored: u128,
    pub total_staked: u64,
    pub stakers: HashMap<Pubkey, StakerAccount>,
}

impl StakingPool {
    pub fn new(reward_rate_per_sec: u64, start_ts: i64) -> Self {
        Self {
            reward_rate_per_sec,
            last_update_ts: start_ts,
            reward_per_token_stored: 0,
            total_staked: 0,
            stakers: HashMap::new(),
        }
    }

    pub fn current_reward_per_token(&self, now: i64) -> u128 {
        if self.total_staked == 0 {
            return self.reward_per_token_stored;
        }
        let elapsed = (now - self.last_update_ts).max(0) as u128;
        let delta = elapsed * (self.reward_rate_per_sec as u128) * REWARD_SCALE
            / (self.total_staked as u128);
        self.reward_per_token_stored + delta
    }

    fn update_user(&mut self, user: Pubkey, now: i64) {
        self.reward_per_token_stored = self.current_reward_per_token(now);
        self.last_update_ts = now;

        let entry = self.stakers.entry(user).or_default();
        let earned_delta = ((entry.staked as u128)
            * (self.reward_per_token_stored - entry.reward_per_token_paid))
            / REWARD_SCALE;
        entry.pending_rewards += earned_delta as u64;
        entry.reward_per_token_paid = self.reward_per_token_stored;
    }

    pub fn stake(&mut self, user: Pubkey, amount: u64, now: i64) -> Result<(), DefiError> {
        if amount == 0 {
            return Err(DefiError::ZeroAmount);
        }
        self.update_user(user, now);
        self.stakers.get_mut(&user).unwrap().staked += amount;
        self.total_staked = self
            .total_staked
            .checked_add(amount)
            .ok_or(DefiError::Overflow)?;
        Ok(())
    }

    pub fn unstake(&mut self, user: Pubkey, amount: u64, now: i64) -> Result<(), DefiError> {
        if amount == 0 {
            return Err(DefiError::ZeroAmount);
        }
        self.update_user(user, now);
        let staker = self.stakers.get_mut(&user).unwrap();
        if staker.staked < amount {
            return Err(DefiError::InsufficientLiquidity);
        }
        staker.staked -= amount;
        self.total_staked -= amount;
        Ok(())
    }

    pub fn claim_rewards(&mut self, user: Pubkey, now: i64) -> u64 {
        self.update_user(user, now);
        let staker = self.stakers.get_mut(&user).unwrap();
        let reward = staker.pending_rewards;
        staker.pending_rewards = 0;
        reward
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distributes_exact_proportional_rewards_in_o1_time() {
        let alice = Pubkey::from_seed_label("alice");
        let bob = Pubkey::from_seed_label("bob");

        // 100 reward tokens/sec starting at t = 0
        let mut pool = StakingPool::new(100, 0);

        // t=0: Alice stakes 1,000 alone for 10 seconds -> earns 1,000 rewards
        pool.stake(alice, 1_000, 0).unwrap();

        // t=10: Bob stakes 3,000 (now Alice has 25%, Bob has 75%)
        pool.stake(bob, 3_000, 10).unwrap();

        // t=30: 20 more seconds pass -> 2,000 rewards split 500 (Alice) / 1,500 (Bob)
        let alice_claimed = pool.claim_rewards(alice, 30);
        let bob_claimed = pool.claim_rewards(bob, 30);

        assert_eq!(alice_claimed, 1_500);
        assert_eq!(bob_claimed, 1_500);
    }
}
