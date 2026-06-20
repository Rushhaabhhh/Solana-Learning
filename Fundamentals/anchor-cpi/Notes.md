## 1. What We Wrote & How It Works

This project demonstrates two core concepts of the Solana programming model: **Cross-Program Invocations (CPIs)** and **Program Derived Addresses (PDAs)**.

### A. The Callee Program (`callee`)
This program acts as a simple state-management microservice.
- **Account State (`CalleeData`)**: A simple structure storing a `value: u64` field.
- **Instruction (`set_value`)**: Mutates this state. Crucially, its accounts context requires a **Signer** representing the `authority`:
  ```rust
  #[derive(Accounts)]
  pub struct SetValue<'info> {
      #[account(mut)]
      pub callee_data: Account<'info, CalleeData>,
      pub authority: Signer<'info>, // Must sign the transaction!
  }
  ```

### B. The Caller Program (`anchor_cpi`)
This program has no state of its own. It acts as an orchestrator that calls the `callee` program via CPI.
- **The PDA (`caller_authority`)**:
  It defines a Program Derived Address derived from the seed `[b"caller-authority"]` using its own Program ID.
  ```rust
  #[account(seeds = [b"caller-authority"], bump)]
  pub caller_authority: AccountInfo<'info>,
  ```
  *Note: A PDA is a public key that does not have a corresponding private key. Thus, no external wallet can sign transactions on behalf of this PDA.*

- **The CPI Call (`do_cpi_set_value`)**:
  Since `callee::set_value` requires the `authority` to be a transaction **Signer**, the caller program must sign on behalf of its own `caller_authority` PDA. It does this on-chain using **PDA seeds signing**:
  ```rust
  // 1. Get the bump derived for caller_authority PDA
  let bump = ctx.bumps.caller_authority;
  // 2. Re-create the seeds used to derive the PDA
  let signer_seeds = &[b"caller-authority".as_ref(), &[bump]];
  let signer = &[signer_seeds.as_slice()];

  // 3. Create the CPI context using CpiContext::new_with_signer
  let cpi_ctx = CpiContext::new_with_signer(
      ctx.accounts.callee_program.to_account_info(),
      callee::cpi::accounts::SetValue {
          callee_data: ctx.accounts.callee_data.to_account_info(),
          authority: ctx.accounts.caller_authority.to_account_info(),
      },
      signer, // Pass the seeds signature!
  );
  ```

### C. The Solana Runtime Signature Verification (CPI under the hood)
When `callee::cpi::set_value(cpi_ctx, value)?` is executed:
1. The Solana runtime receives a CPI request containing the instruction, the accounts list, and the `signer` seeds.
2. The runtime verifies that the calling program (`anchor_cpi`) owns the seeds by deriving the PDA address using:
   $$\text{PDA} = \text{find\_program\_address}(\text{"caller-authority"}, \text{bump}, \text{caller\_program\_id})$$
3. If the derived PDA matches the address of the `authority` account passed in the CPI, the runtime temporarily sets the account's `is_signer` flag to `true` for the scope of the CPI call.
4. The `callee` program receives the instruction, validates that `authority` is indeed a signer, and mutates the data successfully.


## 2. Inspecting the Transactions on Solana Explorer

Since our tests were executed on **Solana Devnet**, these transactions are fully recorded on-chain. You can click the links below to inspect them:

### Step 1: Initialize Callee Data
We initialized the data account directly via the `callee` program, setting the value to `42`.
*   [View Initialize Transaction on Solana Explorer](https://explorer.solana.com/tx/42tvxcuHWQW37LLeo19tpyCpTG2U4usf7uK8qoaEs1cV3nPhHSJJyHeFmCyNpcwJ6xvVdM2ThrBpeX4fD4rXE9WF?cluster=devnet)

### Step 2: Direct Mutation
We mutated the data directly to `100` using the user's wallet as the signing authority.
*   [View Direct Mutation Transaction on Solana Explorer](https://explorer.solana.com/tx/vwQPLPk4HE3urFaUQpi3NGj69dzG3xKQNsRPLaeasvcMigXdJ2hAsqRPZKUpWvjsmdzSaPBYax8cQjn2CKGzuQp?cluster=devnet)

### Step 3: CPI Mutation (PDA Signed)
This is the most interesting transaction. The user wallet initiates a call to the **Caller Program**, which performs a CPI to the **Callee Program** signing as the PDA.
*   [View CPI Mutation Transaction on Solana Explorer](https://explorer.solana.com/tx/58jFNJZrfhDoBVK2bFoRdzPvLffq7j7UYvkwGHLkzajYzZNYtuCGpucnBLd9Y7tNh4R7diLFFYY93unTWtoRX7Xr?cluster=devnet)


### What to Look for in the CPI Explorer Page:

1.  **Instruction History (Call Stack)**:
    If you scroll down to the **Instruction History** section of the CPI transaction, you will see a nested structure:
    *   **Instruction 1 (caller)**: Calls `anchor_cpi::do_cpi_set_value`.
    *   **Instruction 1.1 (inner / callee)**: Calls `callee::set_value`. This shows the Cross-Program Invocation in action!

2.  **Signers**:
    *   Under the outer instruction, only the user's wallet is listed as a signer.
    *   Under the inner instruction, the PDA `caller_authority` (`9pS8...`) is marked as a **Signer** because the caller program signed for it on-chain using seeds.

3.  **Program Logs**:
    In the **Log Messages** dropdown, you can see the synchronous execution flow:
    ```text
    > Program CpiH33ebnXjwF8TDqLNTJorA5KF4njtTonaHkwu298H invoke [1]     # Outer Caller starts
    > Program EaURfo37LEPoh4BdnCwFDGAnmupqoD6TDXQgFmEJZgpT invoke [2]     # Inner Callee starts via CPI
    > Program log: Callee data updated to: 250 by authority: 9pS8...     # Callee completes
    > Program EaURfo37LEPoh4BdnCwFDGAnmupqoD6TDXQgFmEJZgpT consumed 4806 of 188824 compute units
    > Program EaURfo37LEPoh4BdnCwFDGAnmupqoD6TDXQgFmEJZgpT success
    > Program log: CPI completed successfully!                           # Caller completes
    > Program CpiH33ebnXjwF8TDqLNTJorA5KF4njtTonaHkwu298H success
    ```