# Anchor Patterns, Zero-Copy, Pinocchio & Versioned Transactions

While Solana's runtime only understands raw bytes (`&[AccountInfo]` and `&[u8]`), production teams overwhelmingly build with **Anchor** (for developer ergonomics & safety defaults) or **Pinocchio** (for ultra-low Compute Unit / zero-dependency native programs).

---

## 1. Anchor Account Validation Pipeline

Every Anchor instruction automatically runs a strict deserialization & security pipeline before your business logic executes:

```mermaid
flowchart LR
    RAW["Raw AccountInfo + ix_data"] --> IX["1. Match 8-byte global:<ix> discriminator"]
    IX --> OWN["2. Verify account.owner == program_id"]
    OWN --> DISC["3. Verify 8-byte account:<Struct> discriminator<br/>(Rejects Closed [255;8] & Type Cosplay)"]
    DISC --> CON["4. Evaluate Constraints<br/>(Signer, mut, seeds/bump, has_one, constraint)"]
    CON --> LOGIC["5. Execute Handler Logic"]
    LOGIC --> SER["6. Re-serialize modified accounts & check rent"]
```

### Critical Anchor Constraint Reference

| Constraint | What It Enforces | Security Pitfall If Omitted |
| :--- | :--- | :--- |
| `Signer<'info>` | Account signed the transaction (or PDA signed via `invoke_signed`) | Anyone can impersonate an admin or vault owner |
| `#[account(mut)]` | Account is writable in the transaction | Mutations silently fail or panic on commit |
| `#[account(init, payer = ..., space = 8 + T::INIT_SPACE)]` | Allocates via System Program CPI, pays rent, sets discriminator | Without `init`, attacker may pass uninitialized or pre-owned accounts |
| `#[account(seeds = [...], bump = state.bump)]` | Re-derives PDA & verifies canonical bump | Non-canonical bump allows shadow PDAs |
| `#[account(has_one = authority)]` | Enforces `account.authority == authority.key()` | Missing `has_one` allows any random signer to mutate someone else's account |
| `#[account(realloc = new_size, realloc::payer = ..., realloc::zero = true)]` | Resizes account & adjusts rent-exempt lamport delta | Setting `zero = false` leaks stale bytes after shrink-then-grow |
| `#[account(close = destination)]` | Drains lamports, writes `[255; 8]` tombstone, reassigns owner to System Program | Naive lamport drain is vulnerable to same-tx Revival Attacks |

> [!WARNING]
> Avoid `init_if_needed` unless you explicitly re-verify ownership and initialization flags inside your handler — naive usage can allow an attacker to re-initialize or hijack partially initialized accounts.

---

## 2. Zero-Copy Accounts vs. Borsh

Solana's eBPF VM enforces strict memory limits:
- **4 KB (4,096 bytes) per stack frame**
- **32 KB default heap** (configurable up to 256 KB via `RequestHeapFrame`)
- **10 MB max account size** (10 KB max per CPI allocation)

When an account holds a 50 KB orderbook or Merkle tree, standard Borsh deserialization copies all 50 KB onto the heap/stack — instantly blowing the 4 KB stack limit or wasting tens of thousands of Compute Units!

**Zero-Copy (`#[account(zero_copy)]` + `AccountLoader<'info, T>`):**
- Uses `#[repr(C)]` (or `#[repr(C, packed)]`) with explicit alignment padding so the Rust struct's in-memory layout matches the raw account bytes **1:1**.
- Borrows a mutable reference directly into the account's byte buffer (`loader.load_mut()?`) with **0 heap allocations** and **$O(1)$ CUs**.

---

## 3. Anchor vs. Native vs. Pinocchio

| Dimension | Anchor | Native (`solana-program`) | **Pinocchio** (Anza `no_std`) |
| :--- | :--- | :--- | :--- |
| **Learning Curve** | Low (macros handle boilerplate) | High (manual checks) | High (low-level zero-copy) |
| **CU Overhead** | Moderate (~1,500–5,000 CU baseline) | Low | **Minimal** (~100–400 CU baseline) |
| **Binary Size** | Larger (~250–500 KB) | Medium | **Tiny** (~15–50 KB) |
| **Best For** | 90% of dApps, DeFi, fast audits | Legacy SPL programs | High-frequency CLOBs, MEV routers, Core libraries |

---

## 4. Versioned Transactions (`v0`), ALTs & Priority Fees

Solana enforces a strict **1,232-byte** packet MTU (so every transaction fits in a single IPv6 UDP datagram without fragmentation).

- **Legacy Transactions:** Every unique account consumes **32 bytes** in the header — capping a transaction at ~30 accounts (~960 bytes just for pubkeys!).
- **Versioned Transactions (`v0`) + Address Lookup Tables (ALTs):** Frequently reused accounts (mints, vaults, oracles, program IDs) are stored once on-chain in an ALT. A `v0` transaction references each looked-up account with a **1-byte `u8` index** instead of 32 bytes — unlocking up to **256 accounts** in a single atomic arbitrage or Jupiter swap!
- **Priority Fees (`ComputeBudgetProgram`):**
  1. `SetComputeUnitLimit(cu_limit)` — always simulate and tighten this! Requesting the default `200,000` CU when you only use `15,000` makes your tx look 13× less profitable to validators' scheduler.
  2. `SetComputeUnitPrice(micro_lamports_per_cu)` — Priority Fee in lamports = $\lceil \frac{\text{cu\_limit} \times \text{micro\_lamports}}{10^6} \rceil$.
  3. Total Fee = `(5,000 lamports × num_signatures) + priority_fee`.

---

## 5. Hands-On Code

Explore [`05-anchor-patterns`](../../05-anchor-patterns/README.md) for runnable implementations of Anchor constraint guards, `realloc` rent-delta math, `#[repr(C)]` zero-copy orderbook layouts, and `v0` ALT + priority-fee calculators.
