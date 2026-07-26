# Architecture 03 — Account Model, PDAs & Cross-Program Invocations

## The 5 Runtime Ownership Invariants (Enforced by Sealevel)
1. Only an account's **`owner` program** may modify its `data` bytes or **debit** its `lamports`.
2. **Any** program may **credit** (increase) lamports to any writable account.
3. The sum of lamports across all accounts in a transaction MUST be conserved (zero lamports created or destroyed).
4. Reassigning `owner` (`assign`) is only permitted by the current owner AND only when `data` is completely zeroed.
5. Executable accounts are immutable once deployed (upgrades happen via the BPF Loader Upgradeable buffer flow).

## Program Derived Addresses (PDAs) & `invoke_signed`

```mermaid
sequenceDiagram
    participant U as User Wallet (Signer)
    participant A as Caller Program (Vault)
    participant RT as Sealevel Runtime
    participant B as Callee Program (SPL Token)

    U->>A: invoke(withdraw, accounts=[vault_pda, user_ata])
    A->>RT: invoke_signed(token::transfer, seeds=["vault", user, bump])
    RT->>RT: Re-derive PDA == sha256(seeds || caller_program_id || "ProgramDerivedAddress")
    RT->>B: Forward CPI with vault_pda.is_signer = true!
    B->>B: Verify authority.is_signer == true -> Transfer tokens
```

- **Canonical bump:** Use the SDK to derive the address and bump, then verify both against the expected program and seeds.

- Code: `03-pda-cpi-engine/`
