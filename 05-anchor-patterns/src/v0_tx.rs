//! Versioned Transactions (`v0`), Address Lookup Table (ALT) Byte-Savings & Priority Fees.
//!
//! Solana enforces a strict **1,232-byte** packet MTU so every transaction fits inside a
//! single IPv6 UDP datagram. Address Lookup Tables compress 32-byte pubkeys down to 1-byte
//! table indices, dramatically increasing account capacity per transaction.

/// Maximum serialized Solana transaction size (IPv6 MTU minus headers).
pub const MAX_TX_WIRE_SIZE: usize = 1_232;
pub const BASE_FEE_PER_SIGNATURE_LAMPORTS: u64 = 5_000;

/// Estimates wire size (in bytes) of a Legacy Solana transaction.
pub fn estimate_legacy_tx_bytes(
    num_signatures: usize,
    num_accounts: usize,
    instruction_data_len: usize,
) -> usize {
    let sigs = 1 + num_signatures * 64; // compact-u16 len + 64B Ed25519 sigs
    let header_and_blockhash = 3 + 32; // message header + recent blockhash
    let account_keys = 1 + num_accounts * 32;
    let ix_overhead = 1 + 3 + num_accounts + instruction_data_len;
    sigs + header_and_blockhash + account_keys + ix_overhead
}

/// Estimates wire size (in bytes) of a Versioned (`v0`) transaction using 1 Address Lookup Table.
pub fn estimate_v0_alt_tx_bytes(
    num_signatures: usize,
    static_accounts: usize,
    alt_accounts: usize,
    instruction_data_len: usize,
) -> usize {
    let sigs = 1 + num_signatures * 64;
    let version_header_and_blockhash = 1 + 3 + 32; // 0x80 prefix + header + recent blockhash
    let static_keys = 1 + static_accounts * 32;
    let total_accounts = static_accounts + alt_accounts;
    let ix_overhead = 1 + 3 + total_accounts + instruction_data_len;
    // 1 byte table count + 32-byte ALT pubkey + 2 compact-u16 lengths + 1 byte per looked-up index
    let alt_section = if alt_accounts > 0 {
        1 + 32 + 2 + alt_accounts
    } else {
        1
    };
    sigs + version_header_and_blockhash + static_keys + ix_overhead + alt_section
}

/// ComputeBudget fee planner mirroring `ComputeBudgetProgram::set_compute_unit_limit`
/// and `ComputeBudgetProgram::set_compute_unit_price`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComputeBudgetPlan {
    pub num_signatures: u64,
    pub compute_unit_limit: u64,
    /// Micro-lamports per Compute Unit (`1 lamport = 1_000_000 micro-lamports`).
    pub micro_lamports_per_cu: u64,
}

impl ComputeBudgetPlan {
    pub const fn base_fee_lamports(&self) -> u64 {
        self.num_signatures
            .saturating_mul(BASE_FEE_PER_SIGNATURE_LAMPORTS)
    }

    /// Priority fee in lamports: `ceil(cu_limit * micro_lamports_per_cu / 1_000_000)`.
    pub const fn priority_fee_lamports(&self) -> u64 {
        let total_micro = (self.compute_unit_limit as u128) * (self.micro_lamports_per_cu as u128);
        let lamports = total_micro.div_ceil(1_000_000);
        if lamports > u64::MAX as u128 {
            u64::MAX
        } else {
            lamports as u64
        }
    }

    pub const fn total_fee_lamports(&self) -> u64 {
        self.base_fee_lamports()
            .saturating_add(self.priority_fee_lamports())
    }
}

/// Checks the packet bound on the actual serialized transaction.
pub fn validate_packet_size(wire: &[u8]) -> Result<(), &'static str> {
    if wire.len() <= MAX_TX_WIRE_SIZE {
        Ok(())
    } else {
        Err("transaction exceeds the packet limit")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alt_compresses_40_account_dex_swap_under_1232_byte_mtu() {
        // A 40-account Jupiter multi-hop swap overflows Legacy MTU (>1,232B)
        let legacy = estimate_legacy_tx_bytes(1, 40, 64);
        assert!(legacy > MAX_TX_WIRE_SIZE);

        // Moving 36 non-signer pool/mint accounts into an ALT fits comfortably under 1,232B!
        let v0 = estimate_v0_alt_tx_bytes(1, 4, 36, 64);
        assert!(v0 < MAX_TX_WIRE_SIZE);
        assert!(legacy - v0 > 1_000);
    }

    #[test]
    fn computes_exact_priority_fee_and_total_tx_fee() {
        let plan = ComputeBudgetPlan {
            num_signatures: 1,
            compute_unit_limit: 50_000,
            micro_lamports_per_cu: 100_000, // 0.1 lamport per CU
        };
        assert_eq!(plan.base_fee_lamports(), 5_000);
        assert_eq!(plan.priority_fee_lamports(), 5_000);
        assert_eq!(plan.total_fee_lamports(), 10_000);
    }
}
