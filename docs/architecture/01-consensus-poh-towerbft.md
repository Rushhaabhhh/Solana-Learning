# Architecture 01 — Proof of History, Tower BFT, Turbine & Gulf Stream

Solana achieves ~400ms block times and thousands of TPS by removing global consensus round-trips from **time ordering** and **transaction propagation**.

```mermaid
flowchart LR
    CLI["Client / Wallet"] -- "Gulf Stream\n(Direct to next Leader,\nno global mempool)" --> LDR["Current Leader\n(Agave / Firedancer)"]
    LDR -- "Proof of History\n(Sequential SHA-256 VDF)" --> SHR["Turbine Shreds\n(Erasure-coded UDP Tree)"]
    SHR --> VAL["Validators\n(Verify PoH in Parallel)"]
    VAL -- "Tower BFT\n(Exponential Lockout Votes)" --> FIN["Optimistic Confirmation (~400ms)\nFinalized (31+ confirmed slots)"]
```

## The 4 Core Network Innovations
1. **Proof of History (PoH):** A sequential Verifiable Delay Function (continuous SHA-256 chain `H(n) = sha256(H(n-1))`). Production is strictly single-threaded, proving time passed; **verification is embarrassingly parallel** across GPU/CPU cores!
2. **Tower BFT:** A PBFT-style consensus leveraging PoH as a cryptographic clock. Each vote doubles the validator's **lockout** ($2^k$ slots), making switching forks exponentially expensive.
3. **Turbine:** Splits blocks into small UDP packets (**shreds**, <= 1232B MTU) with Reed–Solomon erasure coding and broadcasts them through a stake-weighted multi-layer tree ($O(\log n)$ fanout).
4. **Gulf Stream:** Because the **Leader Schedule** is deterministic for an entire Epoch (~2 days / 432,000 slots), RPC nodes forward transactions straight to the upcoming leader — eliminating global mempool gossip bloat.
