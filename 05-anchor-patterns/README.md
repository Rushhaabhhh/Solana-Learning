# Track 05 — Anchor Patterns, Zero-Copy & Versioned Transactions

Pure-Rust implementations of Anchor's internal validation pipeline, `#[repr(C)]` zero-copy account layouts, Address Lookup Table (ALT) compression, and ComputeBudget priority fee planning.

## Modules

| Module | What You Learn |
| :--- | :--- |
| [constraints.rs](src/constraints.rs) | 8-byte discriminator checks, `owner` validation, `has_one`, canonical PDA verification, `realloc` rent-delta transfers |
| [zero_copy.rs](src/zero_copy.rs) | `#[repr(C)]` 56-byte `LimitOrder` & 3.6 KB `OrderBookPage` operating directly on raw bytes with zero heap allocation |
| [v0_tx.rs](src/v0_tx.rs) | Legacy vs `v0` ALT wire-size calculator against Solana's 1,232-byte IPv6 MTU + `ComputeBudgetPlan` micro-lamport fee math |

## Run Tests

```bash
cargo test -p anchor-patterns
```
