# Track 04 — SPL Token, ATAs & Token-2022 Extensions

Pure-Rust implementation of Solana's shared token program model: `Mint`, `TokenAccount`, deterministic Associated Token Accounts (ATAs), `TransferChecked`, delegate allowances, and Token-2022 extensions.

## Modules

| Module | What You Learn |
| :--- | :--- |
| [state.rs](src/state.rs) | `Mint`, `TokenAccount`, `AccountState`, and `TokenExtensions` Borsh layouts |
| [ata.rs](src/ata.rs) | Canonical Associated Token Account PDA derivation `[wallet, token_program, mint]` |
| [extensions.rs](src/extensions.rs) | Token-2022 `TransferFeeConfig` (ceiling rounding + cap) and `InterestBearingConfig` (continuous compounding) |
| [processor.rs](src/processor.rs) | `TokenLedger` engine: `initialize_mint`, `create_ata`, `mint_to`, `transfer_checked`, `harvest_withheld_tokens_to_mint`, `approve`/`revoke`, `burn`, `freeze`/`thaw` |

## Run Tests

```bash
cargo test -p spl-token-2022
```
