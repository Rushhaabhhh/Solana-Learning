# Tokens, Token-2022 Extensions, NFTs & State Compression

Understanding Solana's token architecture is essential because **unlike Ethereum's ERC-20**, every fungible token on Solana does **not** deploy a separate smart contract. Instead, a single shared program (**SPL Token** or **SPL Token-2022**) owns millions of isolated **Mint** and **Token Account** state accounts.

---

## 1. The Mint / ATA / Owner Relationship

```mermaid
flowchart LR
    WALLET["User Wallet (Owner)<br/>System Program Owned"] -->|authority| ATA["Associated Token Account (ATA)<br/>PDA([wallet, token_prog, mint])<br/>Owned by Token Program"]
    ATA -->|mint pointer| MINT["Mint Account (e.g., USDC)<br/>supply, decimals, mint_authority<br/>Owned by Token Program"]
    PROG["SPL Token / Token-2022 Program<br/>Executable BPF Bytecode"] -.->|owns & mutates| ATA
    PROG -.->|owns & mutates| MINT
```

| Account | Size (Legacy SPL) | Owner | Stores |
| :--- | :---: | :--- | :--- |
| **Mint** | 82 bytes | Token Program | `mint_authority`, `supply`, `decimals`, `is_initialized`, `freeze_authority` |
| **Token Account** | 165 bytes | Token Program | `mint`, `owner`, `amount`, `delegate`, `state`, `is_native`, `delegated_amount`, `close_authority` |
| **ATA** | 165 bytes | Token Program | Deterministic Token Account at PDA `find_program_address([wallet, token_program, mint], ATA_PROGRAM_ID)` |

### Why `TransferChecked` beats `Transfer`
- Legacy `Transfer` only takes `amount: u64` — a buggy UI sending raw units with the wrong decimals (6 vs 9) silently transfers 1,000× too much or too little.
- `TransferChecked` requires passing the **Mint account** and the expected **`decimals: u8`**. It is also **mandatory** for Token-2022 extensions (such as Transfer Fees and Transfer Hooks) because the program must inspect the Mint's TLV extensions during transfer.

---

## 2. SPL Token-2022 (Token Extensions)

Token-2022 (`TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb`) extends the base 82-byte Mint and 165-byte Token Account using a **TLV (Type-Length-Value)** suffix starting at byte offset `166` (for accounts with extensions, padded to avoid colliding with the 165-byte legacy Token Account length).

| Extension | Target | Real-World Use Case |
| :--- | :--- | :--- |
| **Transfer Fees** | Mint + Token Account | Protocol/tax fees in basis points (`bps`) with a `maximum_fee` cap; withheld on recipient accounts and harvested permissionlessly to the Mint |
| **Non-Transferable (Soulbound)** | Mint | KYC credentials, DAO membership badges, university diplomas that can never be transferred |
| **Permanent Delegate** | Mint | Regulated stablecoins & Real-World Assets (RWAs) requiring court-ordered clawbacks or compliance burns |
| **Transfer Hook** | Mint | Invokes a custom external program via CPI on every single transfer (e.g., royalty enforcement, allowlists) |
| **Interest-Bearing** | Mint | Tokenized T-Bills / yield-bearing bonds displaying continuously compounded balances (`amount * e^(r * t)`) without rebasing every account |
| **Confidential Transfers** | Mint + Token Account | Zero-knowledge (ElGamal + Bulletproofs) encrypted token balances and transfer amounts |
| **Metadata Pointer + Token Metadata** | Mint | Stores name, symbol, URI, and custom key-value pairs directly inside the Mint account (no separate Metaplex PDA required) |

---

## 3. NFTs & State Compression (cNFTs)

Solana evolved through three generations of NFT standards to dramatically lower rent costs:

| Generation | Standard | Accounts per NFT | Approx. Rent Cost | Best For |
| :--- | :--- | :---: | :---: | :--- |
| **Gen 1** | Metaplex Token Metadata | 3–4 (Mint + ATA + Metadata + MasterEdition) | ~0.012 SOL | Legacy PFP collections |
| **Gen 2** | **Metaplex Core** | **1** single account | ~0.0029 SOL | Modern 1/1s, gaming assets, plugin-extensible NFTs |
| **Gen 3** | **Bubblegum cNFTs (State Compression)** | **0** per-NFT accounts (1 leaf in a Concurrent Merkle Tree) | ~0.000005 SOL | Million-scale loyalty points, tickets, POAPs, DePIN |

### How State Compression Works
1. Instead of storing each NFT's data in a rent-paying Solana account, the program hashes the NFT metadata into a 32-byte **leaf** and appends it to an on-chain **Concurrent Merkle Tree** (storing only the root + a small changelog buffer + optional upper **canopy**).
2. The full leaf data is emitted in transaction logs/instruction data and indexed off-chain by **DAS (Digital Asset Standard) RPC** indexers (e.g., Helius, Triton).
3. To transfer or burn a cNFT, the user fetches the Merkle proof from the DAS RPC and submits it on-chain. The program verifies the proof against the on-chain root (using the changelog buffer so concurrent transactions in the same slot don't invalidate each other!).

---

## 4. Hands-On Code in This Repo

- Track 03: [`03-pda-cpi-engine`](../../03-pda-cpi-engine/README.md) — Off-curve PDA derivation, `invoke_signed`, CPI call-stack depth, safe account closing.
- Track 04: [`04-spl-token-2022`](../../04-spl-token-2022/README.md) — Executable Mint/ATA engine with `TransferChecked`, `TransferFeeConfig`, `NonTransferable`, `PermanentDelegate`, and `InterestBearing`.
