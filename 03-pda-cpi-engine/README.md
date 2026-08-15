# Track 03 — PDAs, Cross-Program Invocations (CPI) & Safe Closing

Pure-Rust implementation of deterministic off-curve PDA derivation, Solana's CPI execution stack (`invoke` / `invoke_signed`), privilege inheritance validation, and revival-safe account closing.

## How `invoke_signed` Works

```mermaid
sequenceDiagram
    participant User as User Wallet
    participant Caller as Caller Program
    participant RT as Solana Runtime
    participant Callee as Callee Program

    User->>Caller: Top-level Instruction (pda.is_signer = false)
    Caller->>RT: invoke_signed(cpi_ix, signer_seeds)
    RT->>RT: Re-derive PDA = SHA256(signer_seeds || caller_program_id || "ProgramDerivedAddress")
    RT->>RT: Verify PDA matches account in cpi_ix
    RT->>Callee: Invoke [depth + 1] with pda.is_signer = true
    Callee-->>RT: Ok(())
    RT-->>Caller: Return (pda.is_signer privilege expires)
```

## Modules

| Module | What You Learn |
| :--- | :--- |
| [pda.rs](src/pda.rs) | `create_program_address`, `find_program_address` (canonical bump 255→0), `verify_canonical_pda`, seed limits (`16` seeds, `32` bytes each) |
| [cpi.rs](src/cpi.rs) | `CpiRuntime`, `invoke`, `invoke_signed`, max depth 4 enforcement, read-only & signer privilege-escalation defense |
| [close.rs](src/close.rs) | 4-step revival-safe account closing (`CLOSED_ACCOUNT_DISCRIMINATOR = [255; 8]` + owner reset to System Program) |

## Run Tests

```bash
cargo test -p pda-cpi-engine
```

The official address crate provides off-curve PDA checks and canonical derivation. CPI execution is an educational in-memory simulation.
