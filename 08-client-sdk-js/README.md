# Track 08 — Zero-Dependency Solana Client SDK & Wire Serializer (Node.js ESM)

Pure JavaScript (ESM, zero `npm` dependencies) implementation of Solana's client wire format and JSON-RPC 2.0 protocol so you understand every single byte that leaves a wallet before reaching a validator.

## Modules

| Module | What You Learn |
| :--- | :--- |
| [base58.mjs](src/base58.mjs) | Exact Solana/Bitcoin Base58 encoding & decoding with leading-zero preservation |
| [compact_u16.mjs](src/compact_u16.mjs) | Solana wire-format `compact-u16` variable-length integer codec (1–3 bytes) |
| [transaction.mjs](src/transaction.mjs) | Legacy & Versioned `v0` (with Address Lookup Tables) message serializer + 1,232-byte MTU enforcement |
| [rpc.mjs](src/rpc.mjs) | JSON-RPC 2.0 builders (`getBalance`, `getLatestBlockhash`, `simulateTransaction`, `sendTransaction`), commitment validation, and P75 priority fee estimator |

## Run Tests

```bash
node --test tests/*.test.mjs
```
