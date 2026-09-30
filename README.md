# Solana-Learning — Zero-to-Auditor Solana Engineering Masterclass

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Node.js](https://img.shields.io/badge/Client%20SDK-Node.js%20(Zero%20Deps)-green?logo=node.js)
![Offline Tests](https://img.shields.io/badge/Offline%20Verification-cargo%20test%20%2B%20node%20--test-brightgreen)
![License](https://img.shields.io/badge/license-MIT-blue)

A Solana study workspace with local runtime simulations and an eight-track roadmap. The Fundamentals directory contains the original Devnet examples. The local simulations teach account, transaction, and protocol invariants without submitting transactions to a cluster.

---

## 8-Track Learning Architecture

```mermaid
flowchart LR
    T0["Fundamentals/\nAnchor + Devnet CPIs\n+ @solana/kit"] --> T1["01: Core Primitives\nBase58 • SHA-256\nBorsh • Rent"]
    T1 --> T2["02: Sealevel Runtime\nAccount Model • Atomic Tx\nParallel Scheduler • CUs"]
    T2 --> T3["03: PDAs & CPIs\nCanonical Bumps\ninvoke_signed • Close"]
    T3 --> T4["04: SPL & Token-2022\nMint • ATA • Delegates\nTransfer Fees • Soulbound"]
    T4 --> T5["05: Anchor Patterns\nDiscriminators • Zero-Copy\nv0 ALTs • Priority Fees"]
    T5 --> T6["06: DeFi Protocols\nEscrow • AMM (x·y=k)\nStaking • Lending • Oracles"]
    T6 --> T7["07: Security Lab\nDefensive validation tests\n12-Class Audit Checklist"]
    T7 --> T8["08: JS Client SDK\nBase58 • Compact-u16\nv0 Tx Wire • JSON-RPC 2.0"]
```

---

## Verification

```bash
# Fetch locked dependencies once, then verify locally.
cargo fetch --locked
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets -- -D warnings
cargo test --locked --offline --workspace

# Run the zero-dependency Node.js client tests.
node --test 08-client-sdk-js/tests/*.test.mjs
```

---

## Curriculum Index

| Track | Module / Directory | Architecture Guide | Core Engineering Topics |
| --- | --- | --- | --- |
| **00** | [`Fundamentals/`](Fundamentals/) | [`Fundamentals/Notes.md`](Fundamentals/Notes.md) | Live Devnet Anchor programs (`anchor-program`, `anchor-cpi` + Explorer links) & `@solana/kit` transfer script |
| **01** | [`01-core-primitives/`](01-core-primitives/) | [`docs/architecture/01-consensus-poh-towerbft.md`](docs/architecture/01-consensus-poh-towerbft.md) | `Pubkey`, Base58 codec, pure-Rust SHA-256, Anchor 8B discriminators, Borsh codec, Rent-exemption math |
| **02** | [`02-accounts-runtime/`](02-accounts-runtime/) | [`docs/architecture/02-sealevel-ebpf-cu.md`](docs/architecture/02-sealevel-ebpf-cu.md) | Account model, System Program, atomic transaction rollback, Sealevel read/write parallel scheduler, CU metering |
| **03** | [`03-pda-cpi-engine/`](03-pda-cpi-engine/) | [`docs/architecture/03-accounts-pdas-cpis.md`](docs/architecture/03-accounts-pdas-cpis.md) | Off-curve canonical PDA derivation, CPI depth-4 call stack, `invoke_signed` privilege grant, safe account close |
| **04** | [`04-spl-token-2022/`](04-spl-token-2022/) | [`docs/architecture/04-tokens-nfts-compression.md`](docs/architecture/04-tokens-nfts-compression.md) | Mint, TokenAccount, deterministic ATA PDAs, `TransferChecked`, Burn, Delegates, Token-2022 Transfer Fee / Soulbound / Interest |
| **05** | [`05-anchor-patterns/`](05-anchor-patterns/) | [`docs/architecture/05-anchor-and-pinocchio.md`](docs/architecture/05-anchor-and-pinocchio.md) | Discriminator & owner guards, `init`/`realloc`/`close`, `has_one`, Zero-Copy `#[repr(C)]`, v0 ALT compression, Priority Fees |
| **06** | [`06-defi-protocols/`](06-defi-protocols/) | [`docs/architecture/06-defi-math-and-oracles.md`](docs/architecture/06-defi-math-and-oracles.md) | Checked `u128` fixed-point math, PDA Escrow Vault, $x \cdot y = k$ AMM DEX, $O(1)$ Staking Pool, Lending + Liquidation, Oracle guards |
| **07** | [`07-security-auditing/`](07-security-auditing/) | [`docs/security/01-audit-checklist.md`](docs/security/01-audit-checklist.md) | Defensive account, CPI, arithmetic, and lifecycle invariants |
| **08** | [`08-client-sdk-js/`](08-client-sdk-js/) | [`docs/client-ops/01-rpc-indexing-testing.md`](docs/client-ops/01-rpc-indexing-testing.md) | Zero-dep Base58, Compact-u16 shortvec, Legacy & v0 Versioned Transaction wire serializer, JSON-RPC 2.0 & Priority Fee estimator |

---

## Study Atlas
- **[Master Solana Resource Atlas (`docs/resources.md`)](docs/resources.md)** — Official Solana/Anza/Anchor docs, Helius deep dives, RareSkills, Sealevel Attacks, YouTube channels, and LiteSVM/Mollusk/Surfpool testing ecosystem.
