# Track 02 — Accounts Model, System Program & Sealevel Runtime

Pure-Rust simulation of Solana's accounts database, native System Program, atomic `Bank` execution engine, and Sealevel parallel transaction scheduler.

## Architecture

```mermaid
flowchart LR
    TX["Transaction (Instructions + Signers + CU Limit)"] --> SL["Sealevel Lock Analyzer"]
    SL -->|Non-overlapping R/W sets| W1["Parallel Wave 0"]
    SL -->|Write-Lock Contention| W2["Sequential Wave 1..N"]
    W1 --> BANK["Atomic Bank Execution"]
    BANK --> SNAP["1. Snapshot Accounts"]
    SNAP --> EXEC["2. Dispatch Programs & Meter CUs"]
    EXEC --> CHECK["3. Verify Conservation + Readonly + Rent"]
    CHECK -->|Pass| COMMIT["Commit & Reap 0-Lamport Accounts"]
    CHECK -->|Any Error| ROLLBACK["Restore Pre-Tx Snapshot"]
```

## Modules

| Module | What You Learn |
| :--- | :--- |
| [account.rs](src/account.rs) | `Account`, `AccountMeta` (`is_signer`, `is_writable`), `Instruction`, `Transaction`, `RuntimeError` |
| [system_program.rs](src/system_program.rs) | Native `CreateAccount`, `Transfer`, `Assign` (zero-data rule), `Allocate` |
| [runtime.rs](src/runtime.rs) | Atomic `Bank` execution, full snapshot rollback, global lamport conservation, CU metering, rent checks |
| [sealevel.rs](src/sealevel.rs) | Upfront read/write access-set extraction, read-read parallelism, and hot-account write-lock bottlenecks |

## Run Tests

```bash
cargo test -p accounts-runtime
```
