//! Sealevel Parallel Execution Scheduler.
//!
//! Unlike single-threaded EVM execution, Solana transactions declare every account
//! they will read or write upfront via `AccountMeta`. Sealevel uses these lock sets
//! to run non-overlapping transactions concurrently across validator CPU cores:
//! - Read + Read on the same account  => PARALLEL SAFE
//! - Write + Read on the same account => CONFLICT (must serialize)
//! - Write + Write on the same account => CONFLICT (must serialize)

use crate::account::Transaction;
use core_primitives::Pubkey;
use std::collections::HashSet;

#[derive(Clone, Debug, Default)]
pub struct AccessSet {
    pub reads: HashSet<Pubkey>,
    pub writes: HashSet<Pubkey>,
}

impl AccessSet {
    pub fn from_transaction(tx: &Transaction) -> Self {
        let mut set = Self::default();
        for ix in &tx.instructions {
            // Program account itself is read-only during execution
            set.reads.insert(ix.program_id);
            for meta in &ix.accounts {
                if meta.is_writable {
                    set.writes.insert(meta.pubkey);
                    set.reads.remove(&meta.pubkey);
                } else if !set.writes.contains(&meta.pubkey) {
                    set.reads.insert(meta.pubkey);
                }
            }
        }
        set
    }

    pub fn conflicts_with(&self, other: &Self) -> bool {
        !self.writes.is_disjoint(&other.writes)
            || !self.writes.is_disjoint(&other.reads)
            || !self.reads.is_disjoint(&other.writes)
    }
}

pub fn tx_conflicts(a: &Transaction, b: &Transaction) -> bool {
    AccessSet::from_transaction(a).conflicts_with(&AccessSet::from_transaction(b))
}

/// Groups transaction indices into sequential parallel execution waves while preserving
/// relative ordering between any pair of conflicting transactions.
///
/// Every transaction inside a single wave can execute simultaneously on separate threads.
pub fn schedule_parallel_waves(txs: &[Transaction]) -> Vec<Vec<usize>> {
    let sets: Vec<AccessSet> = txs.iter().map(AccessSet::from_transaction).collect();
    let mut waves: Vec<Vec<usize>> = Vec::new();
    let mut assigned_wave: Vec<usize> = vec![0; txs.len()];

    for (idx, set) in sets.iter().enumerate() {
        // Must be placed strictly after the latest wave of any earlier conflicting transaction
        let mut min_wave = 0usize;
        for prev in 0..idx {
            if set.conflicts_with(&sets[prev]) {
                min_wave = min_wave.max(assigned_wave[prev] + 1);
            }
        }

        while waves.len() <= min_wave {
            waves.push(Vec::new());
        }
        waves[min_wave].push(idx);
        assigned_wave[idx] = min_wave;
    }

    waves
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::{AccountMeta, Instruction};
    use crate::system_program::SystemInstruction;

    #[test]
    fn schedules_disjoint_and_read_shared_transactions_in_single_wave() {
        let alice = Pubkey::from_seed_label("alice");
        let bob = Pubkey::from_seed_label("bob");
        let carol = Pubkey::from_seed_label("carol");
        let dave = Pubkey::from_seed_label("dave");
        let shared_oracle = Pubkey::from_seed_label("pyth_sol_usd");
        let dex_program = Pubkey::from_seed_label("dex");

        // Tx 0: Alice -> Bob (writes alice, bob)
        let tx0 = Transaction::new(
            vec![SystemInstruction::transfer_ix(alice, bob, 100)],
            vec![alice],
        );
        // Tx 1: Carol -> Dave (writes carol, dave) - completely disjoint from Tx 0
        let tx1 = Transaction::new(
            vec![SystemInstruction::transfer_ix(carol, dave, 200)],
            vec![carol],
        );
        // Tx 2: Reads shared_oracle, writes a third account
        let pool_a = Pubkey::from_seed_label("pool_a");
        let tx2 = Transaction::new(
            vec![Instruction::new(
                dex_program,
                vec![
                    AccountMeta::new_readonly(shared_oracle, false),
                    AccountMeta::new(pool_a, false),
                ],
                vec![],
            )],
            vec![],
        );
        // Tx 3: Also reads shared_oracle, writes pool_b (Read+Read is parallel safe!)
        let pool_b = Pubkey::from_seed_label("pool_b");
        let tx3 = Transaction::new(
            vec![Instruction::new(
                dex_program,
                vec![
                    AccountMeta::new_readonly(shared_oracle, false),
                    AccountMeta::new(pool_b, false),
                ],
                vec![],
            )],
            vec![],
        );

        let waves = schedule_parallel_waves(&[tx0, tx1, tx2, tx3]);
        assert_eq!(waves, vec![vec![0, 1, 2, 3]]);
    }

    #[test]
    fn serializes_hot_account_write_conflicts_across_waves() {
        let hot_pool = Pubkey::from_seed_label("usdc_sol_pool");
        let u1 = Pubkey::from_seed_label("u1");
        let u2 = Pubkey::from_seed_label("u2");
        let u3 = Pubkey::from_seed_label("u3");
        let dex = Pubkey::from_seed_label("dex");

        let mk_swap = |user: Pubkey| {
            Transaction::new(
                vec![Instruction::new(
                    dex,
                    vec![
                        AccountMeta::new(user, true),
                        AccountMeta::new(hot_pool, false),
                    ],
                    vec![],
                )],
                vec![user],
            )
        };

        let waves = schedule_parallel_waves(&[mk_swap(u1), mk_swap(u2), mk_swap(u3)]);
        // All three contend on writable `hot_pool`, forcing 3 sequential waves (write-lock bottleneck)
        assert_eq!(waves, vec![vec![0], vec![1], vec![2]]);
    }
}
