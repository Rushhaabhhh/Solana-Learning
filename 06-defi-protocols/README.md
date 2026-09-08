# Track 06 — Production Solana DeFi Protocols

Executable pure-Rust implementations of the core Solana DeFi primitives, complete with checked `u128` fixed-point math, protocol-safe rounding, and invariant proofs.

## Modules

| Module | Protocol & Key Concepts |
| :--- | :--- |
| [math.rs](src/math.rs) | `mul_div_floor`, `mul_div_ceil`, exact Newton-Raphson `isqrt_u128` |
| [escrow.rs](src/escrow.rs) | Trustless PDA Escrow Vault (`make`, `take`, `cancel`) backed by `TokenLedger` |
| [amm.rs](src/amm.rs) | Constant-Product AMM ($x \cdot y = k$), 30bps fee, `MINIMUM_LIQUIDITY` inflation lock, `min_amount_out` slippage guard |
| [staking.rs](src/staking.rs) | $O(1)$ Synthetix-style reward accumulator (`1e18` precision, zero loops over stakers) |
| [lending.rs](src/lending.rs) | Over-collateralized Lending Pool, kinked utilization APR, LTV & Health Factor, liquidation bonus |
| [oracle.rs](src/oracle.rs) | Pyth/Switchboard-style price validation: staleness, confidence interval, and EMA deviation guards |

## Run Tests

```bash
cargo test -p defi-protocols
```
