# Track 07 — Defensive Solana program review

Verify signer roles, account ownership and layout, trusted CPI targets, canonical
PDAs, checked fee arithmetic, account closing, and distinct writable roles in
local Rust fixtures.

Run `cargo test --locked -p security-auditing` from the workspace root.
Use the [audit checklist](../docs/security/01-audit-checklist.md) when reviewing
the earlier tracks.
