# Architecture 02 — Sealevel Parallelism, sBPF VM & Compute Units

## Sealevel Parallel Execution Engine

```mermaid
flowchart TD
    TX1["Tx 1: Write [A, B], Read [Sys]"] --> SCH["Sealevel Lock Scheduler"]
    TX2["Tx 2: Write [C, D], Read [Sys]"] --> SCH
    TX3["Tx 3: Write [B, E], Read [Sys]"] --> SCH
    SCH --> W1["Wave 1 (Parallel):\nTx 1 ∥ Tx 2\n(Disjoint write locks!)"]
    W1 --> W2["Wave 2 (Sequential after Tx 1):\nTx 3\n(Contended write on Account B)"]
```

Because every Solana transaction **upfront declares every account it will read or write**, Sealevel schedules non-overlapping transactions across CPU cores simultaneously. Two transactions conflict iff one writes an account that the other reads or writes.

## Hard On-Chain Runtime Limits (Know These Cold!)

| Limit | Value | Engineering Implication |
| --- | ---: | --- |
| **Max Transaction Packet Size** | **1,232 bytes** (IPv6 MTU) | Use **Address Lookup Tables (v0 ALTs)** to fit 30+ accounts |
| **Default / Max Compute Units (CU)** | **200,000** / **1,400,000 CU** per tx | Request exact CU via `SetComputeUnitLimit` to pay lower priority fees |
| **Stack Frame Size (sBPF)** | **4 KB** per call frame | Never allocate large structs on stack — use `Box<Account<T>>` or `zero_copy`! |
| **Default Heap Size** | **32 KB** (max 256 KB via instruction) | Minimize `Vec`/`String` cloning inside hot program loops |
| **Max Account Data Size** | **10 MB** (10 KB max per `realloc` / CPI) | Chunk large allocations across instructions or use PDAs as shards |
| **Max CPI Nesting Depth** | **4** | Design flat composable program architectures |
| **Contested Account Cap (SIMD-0306)** | Up to **40%** of block CUs (Agave 3.0) | Reduces hot-state AMM pool bottlenecks while protecting block diversity |

- Code: `02-accounts-runtime/` (working Sealevel parallel scheduler, CU meter, atomic rollback)
