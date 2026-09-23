## 1. Network Architecture & Execution Topology

- **Block Production:** Fixed block time of ~400ms. High-speed finality requires strict execution path optimization.
- **State Transparency:** Public ledger maps all global modifications in plaintext. All private application payloads must be encrypted off-chain.
- **Sealevel Engine & Compute Units (CUs):** Bundled operations utilize CUs. The **Agave 3.0** runtime (under **SIMD-0306**) allows isolated, highly contested accounts to claim up to **40% of a block's total CU limit**, eliminating localized transaction locking choke points.
- **Network Nodes Architecture:**
    - **Validators (Consensus):** Independent physical infrastructure processing execution vectors, validating hashes, and generating votes to advance the immutable state tip.
    - **RPC Nodes (Relays):** Application entry points. They ingest API payloads (HTTP/WS), simulate the instruction context, and hot-route packets to the leading validator.

## 2. Dev Environment Stack (2026 Blueprint)

- **Compiler Engine:** Rust (v1.93+) targeting eBPF (Extended Berkeley Packet Filter) virtual bytecode.
- **CLI Infrastructure:** **Agave CLI (v3.0+)** forked by Anza. Orchestrates native ledger interaction, cryptographic signing, and explicit bytecode loading.
- **Framework Layer:** **Anchor Framework (v1.0+)** manages account serialization, type boundaries, invariant assertions, and compilation of client-consumable JSON Interface Description Languages (IDLs).
- **Sandbox Simulation:** **Surfpool CLI** (Superseding `solana-test-validator`). Leverages *Just-In-Time (JIT) live RPC mirroring* to dynamically construct local mainnet contexts without massive snapshot downloads. Integrates declarative Infrastructure as Code (IaC) deployment workflows.

## 3. Cryptography & Ledger Mathematics

- **Signature Standard:** Derived via the **Ed25519** elliptic curve.
- **Keypairs:** Consist of a 32-byte Public Key (Base58 encoded) serving as the unique network pointer, and a 64-byte Private Key (stored as a JSON raw byte array in local file-system `id.json` keys) used to sign for state mutation.
- **Address Optimization:** `solana-keygen grind` handles brute-force parallelized key generation to compute specific vanity address patterns. Compute complexity scales exponentially per character.
- **Storage Economic Matrix (Rent Exemption):**
    - On-chain space allocations incur byte-proportional costs.
    - All newly instantiated accounts must sustain a minimum Lamport balance matching the **rent-exemption threshold** (equivalent to ~2 years of theoretical runtime cost).
    - Closing an account allows for a complete refund of deposited Lamports.
- **Network Denominations:** Base metric is the **Lamport** (Integer logic). Fractional values are invalid.
    
    $$
    1 SOL = 10^9  Lamports
    $$
    

## 4. The Global Account Model

Solana isolates logic from state using a strict Account Model rather than UTXO or standard VM object paradigms.

### Account Architecture

Every address on-chain represents a structured data cell containing:

| **Component** | **Type** | **Responsibility** |
| --- | --- | --- |
| **Lamports** | `u64` | Token balance holding network value and rent security. |
| **Owner** | `Pubkey` | The specific executable Program allowed to mutate this account. |
| **Data** | `Vec<u8>` | Raw, arbitrary byte matrix containing application state variables. |
| **Executable Flag** | `bool` | Runtime bit indicating if the account contains executable eBPF bytecode. |

## 5. Instructions vs. Transactions

### The Instruction Atom

The absolute baseline transaction element. Every discrete program instruction explicitly encapsulates:

1. **Program ID (`Pubkey`):** Address of the executable program to run.
2. **Accounts Array (`Vec<AccountMeta>`):** Comprehensive list of target accounts, each rigidly marked as `writable` or `readonly`, and `signer` or `non-signer`.
3. **Instruction Data (`Vec<u8>`):** Serialized byte vector passing the target function identifier and its required arguments.

### The Transaction Wrapper

An atomic execution vector containing:

- An array of distinct Instructions.
- A designated **Fee Payer** signature to cover standard and prioritization network fees.
- A **Lifetime Signature Blockhash** ensuring execution validity within a short window to prevent transaction replay attempts.

### Execution Guarantees

- **Determinism:** Accounts must be pre-declared. Non-overlapping states execute in parallel via the Sealevel engine; overlapping states collapse to sequential processing.
- **Strict Atomicity:** If any instruction fails within a transaction sequence, the entire transaction aborts. All state updates across the bundle are rolled back instantly.
- **Fee Forfeiture:** Aborted or failing transactions still consume execution compute; the designated Fee Payer permanently loses their baseline fee.

## 6. Anchor State Architecture & Layout Rules

- **Program Statelessness:** Programs are read-only compiled code libraries. They store zero localized variables. State *must* live in separate external data accounts owned by the Program ID.
- **Discriminator Layouts (The 8-Byte Rule):**
    - **Instruction Discriminator:** The first 8 bytes of an incoming instruction data payload contain a cryptographic hash of the function name. Anchor uses this to dispatch control flow to the proper Rust method.
    - **Account Discriminator:** The first 8 bytes of any initialized state data account hold a distinct type signature. It acts as an immutable shield, blocking malicious account-substitution exploits (e.g., passing a `UserData` account when the program expects `GlobalConfig`).
- **The Initialization Lifecycle (`init`):** Combines multiple actions into one cross-program instruction pipeline:
    1. Calls the native **System Program** to allocate raw space.
    2. Transfers the exact rent-exempt Lamport minimum from the signer's wallet.
    3. Overwrites the account's owner field to match the invoking custom Program ID.
- **Error Handling Strategy:** Throwing custom macros (`err!(MyProgramError::Variant)`) halts execution, completely reverts the state tree, and bubbles clean error codes up into the validator receipt log.
- **Return Data Channel:** Instructions can return tight, transient computation packets directly within the block transaction receipt, eliminating the overhead of gas-intensive storage changes.

## 7. Fast-Reference Cluster Mapping

- **`Mainnet-Beta`:** Production network. High performance, real asset value, live economic throughput.
- **`Devnet`:** Application testing cluster. Connects to valueless faucets for rapid smart contract validation and protocol staging.
- **`Testnet`:** Exclusively for Core Developers and Validators to verify runtime client releases and stress-test consensus upgrades. *Do not deploy client apps here.*
- **`Localnet` (via Surfpool):** Local loopback sandbox (`127.0.0.1`). Offers near-zero latency execution, immediate slot production, and offline isolation.

## 8. Execution Security & Signer Authorization

Because Solana programs are fully public and stateless, any actor can construct a raw transaction targeting any deployed instruction. Security must be strictly enforced at the account-validation level.

- **The Authority Pattern:** Access control is achieved by storing an "Authority" (a user's `Pubkey`) directly inside the data payload of a state account upon its initialization.
- **The Signer Constraint (`is_signer`):** Checking that the transaction includes the authority's public key is inherently insecure (a malicious actor could simply pass someone else's public key). The program must explicitly assert that the authority account is a **Signer**.
- **Runtime Verification:** When an account is flagged as a signer, the Solana runtime pre-verifies the Ed25519 cryptographic signature generated by that account's private key *before* program execution begins. If the program checks `is_signer` and it evaluates to true, the caller's identity is cryptographically guaranteed.

## 9. Cross-Program Invocations (CPIs)

Solana achieves high composability by allowing deployed programs to interact natively with one another during execution.

- **Execution Flow:** A CPI occurs when Program A (the Caller) halts its own logic to invoke an instruction on Program B (the Callee).
- **Inner Instructions:** The runtime records these nested calls as "Inner Instructions" within the transaction receipt.
- **Inherited Atomicity:** CPIs operate under the same strict atomicity rules as standard transactions. If Program B panics, throws a custom error, or runs out of Compute Units, the entire top-level transaction initiated by Program A immediately aborts and all state is reverted.
- **Privilege Extension:** Program A must forward the required accounts to Program B. If an account signed the top-level transaction for Program A, Program A can forward that "signer" privilege down to Program B.

## 10. Program Derived Addresses (PDAs)

PDAs are the foundational architecture for state mapping and program sovereignty on Solana. They solve the problem of relational data storage without relying on centralized databases.

- **Cryptographic Reality (Off-Curve):** A PDA is a 32-byte address that has been intentionally pushed *off* the Ed25519 elliptic curve. Because it is off-curve, **no private key exists** for a PDA. A human cannot directly sign for it.
- **Deterministic Derivation:** PDAs are generated predictably using a combination of arbitrary byte arrays (`seeds`), a cryptographic `bump` (an integer used to push the address off-curve), and the specific `Program ID`.
- **On-Chain Hashmaps:** Developers use PDAs to create deterministic relational state. By using a user's wallet address as a seed (e.g., `["user_profile", User_Wallet_Pubkey]`), the client application can instantly calculate the exact address where that specific user's data is stored, eliminating the need to track random keypairs.

## 11. PDA Signatures & The `invoke_signed` Call

Since PDAs lack private keys, they utilize a unique runtime mechanism to authorize state changes and interact with other programs.

- **Programmatic Sovereignty:** While a human cannot sign for a PDA, the specific Program that the PDA was derived from *can* sign on its behalf during a CPI.
- **The `invoke_signed` Mechanism:** When Program A calls Program B and needs to prove authority over its PDA, it uses the `invoke_signed` system call instead of a standard CPI.
- **Seed Verification Engine:** Instead of providing a cryptographic signature, Program A provides the Sealevel runtime with the exact array of `seeds` and the `bump` used to create the PDA.
- **Runtime Grant:** The runtime recalculates the address using those seeds and Program A's ID. If the resulting hash perfectly matches the PDA passed into the instruction, the runtime legally grants `signer` privileges to that account for the duration of the inner instruction, satisfying Program B's security checks.

## Reviewing account constraints

When revisiting the Devnet examples, use the
[program audit checklist](../docs/security/01-audit-checklist.md) to identify the
required signer, owner, and account layout for each instruction. Run the Track 07
fixtures locally to practice checking these invariants.
