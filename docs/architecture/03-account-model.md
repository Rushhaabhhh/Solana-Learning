# Accounts, rent and atomic transactions

The runtime addresses accounts by public key. An account has lamports, data,
an owner program, and an executable flag. Instructions declare the accounts
they need and whether each account is writable or requires a signature.

Data allocations normally need a rent-exempt lamport balance proportional
to their size. Reallocation can change the required balance. The simulator
checks this requirement on changed accounts and uses a fixed educational
rent configuration.

```mermaid
flowchart LR
    A[Transaction and account metadata] --> B[Validate signers and load accounts]
    B --> C[Execute instructions in order]
    C --> D{All instructions and invariants pass?}
    D -->|Yes| E[Commit account updates]
    D -->|No| F[Restore the account snapshot]
```

Solana's transaction atomicity means account-data updates commit together.
The simulator focuses on those state changes and has no transaction fee
settlement. See the [Solana account model](https://solana.com/docs/core/accounts)
and [transaction documentation](https://solana.com/docs/core/transactions).
