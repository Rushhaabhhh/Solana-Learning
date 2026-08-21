//! Versioned Transactions (`v0`), Address Lookup Table (ALT) Byte-Savings & Priority Fees.
//!
//! Solana enforces a strict **1,232-byte** packet MTU so every transaction fits inside a
//! single IPv6 UDP datagram. Address Lookup Tables compress 32-byte pubkeys down to 1-byte
//! table indices, dramatically increasing account capacity per transaction.

/// Maximum serialized Solana transaction size (IPv6 MTU minus headers).
pub const MAX_TX_WIRE_SIZE: usize = 1_232;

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
