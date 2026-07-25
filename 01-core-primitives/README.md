# Track 01 — Solana Core Primitives (`core-primitives`)

Zero-dependency Rust implementations of Solana's cryptographic and wire-format foundations:
- `Pubkey` + Lamports/SOL conversion (`src/pubkey.rs`)
- Base58 encoder & decoder (`src/base58.rs`)
- Pure-Rust SHA-256 + Anchor 8-byte discriminators (`src/sha256.rs`)
- Borsh binary serialization (`src/borsh.rs`)
- Rent-exemption & `realloc` cost calculator (`src/rent.rs`)

```bash
cargo test -p core-primitives
```
