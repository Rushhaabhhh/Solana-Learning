# Solana Developer & Auditor Resource Atlas

Curated authoritative documentation, engineering blogs, security repositories, YouTube channels, and modern testing frameworks for Solana development.

---

## 1. Official Documentation & Protocol Specs

| Resource | Focus | Link |
| --- | --- | --- |
| **Solana Official Docs** | Core concepts, accounts, transactions, CPIs, PDAs, RPC API | https://solana.com/docs |
| **Solana Cookbook** | Practical recipes for wallets, tokens, priority fees, ALTs | https://solana.com/developers/cookbook |
| **Anchor Framework Docs** | Account constraints, macros, IDL generation, CPI helpers | https://www.anchor-lang.com/docs |
| **Anza Agave Validator Repo** | Reference Solana validator client & runtime internals | https://github.com/anza-xyz/agave |
| **Solana Improvement Documents (SIMDs)** | Protocol upgrades (SIMD-0306, Firedancer, fee markets) | https://github.com/solana-foundation/solana-improvement-documents |
| **SPL Token & Token-2022 Docs** | Fungible tokens, ATAs, Transfer Fees, Hooks, Confidential Transfers | https://spl.solana.com/token-2022 |
| **Metaplex Developer Hub** | Metaplex Core NFTs, Bubblegum cNFTs, Token Metadata | https://developers.metaplex.com/ |
| **`@solana/kit` (Web3.js v2)** | Modern modular tree-shakeable TypeScript client SDK | https://github.com/anza-xyz/kit |
| **Pinocchio (`no_std` Solana)** | Zero-dependency, ultra-low-CU native Solana program library | https://github.com/anza-xyz/pinocchio |

---

## 2. Deep Technical Blogs & Curricula

- **Helius Engineering Blog** (deepest articles on PoH, Turbine, Priority Fees, Jito, sBPF, Compression): https://www.helius.dev/blog
- **RareSkills — 60 Days of Solana** (step-by-step Anchor & security curriculum): https://www.rareskills.io/solana-tutorial
- **Blueshift / Turbine / Ackee School of Solana** (hands-on cohorts & challenges): https://ackee.xyz/school-of-solana

---

## 3. Security & Auditing Gold Standards

- [Solana developer documentation](https://solana.com/docs) — account validation, transaction structure, and program testing references.
- **Solana Security Workshop (Neodyme)**: https://workshop.neodyme.io/
- **SlowMist Solana Smart Contract Security Best Practices**: https://github.com/slowmist/solana-smart-contract-security-best-practices
- **OtterSec Public Audit Reports**: https://github.com/otter-sec/public-audits

---

## 4. Top YouTube Channels

| Channel | Best For | Link |
| --- | --- | --- |
| **Solana Foundation (`@SolanaFndn`)** | Breakpoint core protocol talks, Firedancer, Agave architecture | https://www.youtube.com/@SolanaFndn |
| **Solana Developers (`@SolanaDevs`)** | Official bootcamp, Anchor, Token-2022, `@solana/kit`, LiteSVM | https://www.youtube.com/@SolanaDevs |
| **Ackee Blockchain Security (`@ackeeblockchain`)** | School of Solana lectures & secure program review | https://www.youtube.com/@ackeeblockchain |
| **Helius (`@helius_labs`)** | Deep validator, RPC, indexing, and MEV engineering talks | https://www.youtube.com/@helius_labs |

---

## 5. Modern Local Testing Stack

| Tool | Speed | Best For | Link |
| --- | --- | --- | --- |
| **Mollusk SVM** | Microseconds | Isolated single-instruction CU profiling & unit testing | https://github.com/anza-xyz/mollusk |
| **LiteSVM** | Milliseconds | Fast in-process multi-instruction Rust & TS integration tests | https://github.com/LiteSVM/litesvm |
| **Surfpool** | Instant JIT | Localnet with live Mainnet account mirroring (replaces `solana-test-validator`) | https://docs.surfpool.run/ |
