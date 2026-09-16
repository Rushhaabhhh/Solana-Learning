# Client SDKs, RPC Operations, Indexing & Local Testing Stack

Shipping a Solana application requires mastering the off-chain lifecycle: building compact transactions, landing them reliably during congestion, indexing state updates, and testing at sub-millisecond speed.

---

## 1. TypeScript SDKs: `@solana/kit` (v2) vs `@solana/web3.js` (v1)

| Feature | Legacy `@solana/web3.js` (v1) | Modern `@solana/kit` (v2) |
| :--- | :--- | :--- |
| **Bundle Size** | Large (~300 KB+ monolithic) | Tree-shakeable functional modules (~30 KB) |
| **Crypto** | JS polyfills (`tweetnacl`, `bn.js`) | Native WebCrypto Ed25519 + JS `BigInt` |
| **Types** | Class-based (`PublicKey`, `Connection`) | Branded immutable strings (`Address`, `Signature`) |
| **Composition** | Imperative builders | Composable `pipe(...)` transaction builders |

See [`Fundamentals/demo.ts`](../../Fundamentals/demo.ts) for a live `@solana/kit` v2 Devnet SOL transfer and [`08-client-sdk-js`](../../08-client-sdk-js/README.md) for a zero-dependency wire-format transaction serializer & RPC client.

---

## 2. RPC Commitment Levels

```mermaid
flowchart LR
    P["processed (~400ms)<br/>Leader executed tx<br/>May still fork"] --> C["confirmed (~600-800ms)<br/>66%+ stake voted<br/>Safe for most UIs"]
    C --> F["finalized (~12.8s)<br/>31+ rooted slots<br/>Irreversible (use for CEX deposits)"]
```

- **`processed`:** Fastest feedback, but the block can still be skipped/dropped by the cluster.
- **`confirmed`:** Optimistically confirmed by a supermajority (>66.6%) of active stake — Solana has never rolled back a confirmed block in production; standard default for dApps.
- **`finalized`:** Grounded by 31+ subsequent confirmed blocks — mandatory for bridges, custody, and exchange deposits.

---

## 3. Production Transaction Landing Playbook

1. **Fetch `getLatestBlockhash` (`confirmed`)** — remember both `blockhash` and `lastValidBlockHeight` (valid for ~150 slots / ~60–90 seconds).
2. **Simulate First (`simulateTransaction`)** — measure `unitsConsumed`, then add a 10–15% buffer into `ComputeBudgetProgram::setComputeUnitLimit`. Never ship the default 200,000 CU limit on simple instructions!
3. **Estimate Priority Fees (`getRecentPrioritizationFees`)** — pass the writable hot accounts (e.g., AMM pool pubkey) to query **local fee market** rates rather than global averages, and pick the 75th–90th percentile in `microLamports`.
4. **Send with `skipPreflight: false` (or `true` after manual simulation) + Retry Loop** — re-broadcast the exact same signed bytes every ~2 seconds until confirmed or `currentBlockHeight > lastValidBlockHeight` (never re-sign with a new blockhash until the old one expires, or you risk double execution!).
5. **MEV Protection & Bundles:** For arbitrage or sandwich-sensitive swaps, submit via Jito Bundles or SWQoS (Stake-Weighted Quality of Service) RPC endpoints.

---

## 4. Indexing & Streaming Architecture

Never poll `getProgramAccounts` on a public RPC in production!

| Tool | Mechanism | Best For |
| :--- | :--- | :--- |
| **Yellowstone Geyser gRPC** | Direct validator plugin streaming account/tx/slot diffs | Ultra-low-latency trading bots, DEX aggregators, custom DBs |
| **Helius Webhooks / LaserStream** | Managed decoded transaction webhooks & gRPC | Notifications, wallets, backend event pipelines |
| **DAS (Digital Asset Standard) API** | Off-chain Merkle proof & metadata indexer | Metaplex Core NFTs, Bubblegum cNFTs, Token-2022 metadata |
| **Carbon / Vixen** | Rust modular indexing pipelines | Self-hosted Postgres/ClickHouse protocol analytics |

---

## 5. Modern Solana Testing Pyramid

| Layer | Tool | Speed | Purpose |
| :--- | :--- | :---: | :--- |
| **Unit / Math / Invariants** | `cargo test` | <1 ms | Pure Rust math, Borsh, state transitions (Tracks 01–07) |
| **Single-Instruction Profiling** | **Mollusk** | <1 ms | Exact eBPF Compute Unit benchmarking per instruction |
| **Multi-Tx Integration** | **LiteSVM** | ~1–5 ms | In-process Bank VM (Rust & TypeScript) replacing slow `solana-test-validator` |
| **Mainnet Fork Testing** | **Surfpool** | ~100 ms | Local validator with Just-In-Time (JIT) mainnet account & program cloning |
| **Fuzzing / Property Tests** | **Trident** | Continuous | Guided fuzzing of Anchor programs to find unexpected invariant breaks |
