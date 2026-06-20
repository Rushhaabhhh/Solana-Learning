import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { AnchorProgram } from "../target/types/anchor_program";
import { assert } from "chai";

describe("anchor-program - Account Ownership Demonstration", () => {
  // Configure the client to use the provider environment.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.AnchorProgram as Program<AnchorProgram>;

  // Generate a keypair for our state account
  const stateAccount = anchor.web3.Keypair.generate();

  it("1. Initializes the state account and verifies program ownership", async () => {
    const initialData = new anchor.BN(42);

    const tx = await program.methods
      .initialize(initialData)
      .accounts({
        stateAccount: stateAccount.publicKey,
        user: provider.wallet.publicKey,
      })
      .signers([stateAccount])
      .rpc();

    console.log("Initialization transaction signature:", tx);

    // Fetch the deserialized account data via Anchor
    const accountState = await program.account.stateAccount.fetch(stateAccount.publicKey);
    assert.ok(accountState.authority.equals(provider.wallet.publicKey));
    assert.equal(accountState.data.toString(), "42");

    // Fetch the raw account info to inspect on-chain ownership
    const accountInfo = await provider.connection.getAccountInfo(stateAccount.publicKey);
    assert.ok(accountInfo !== null, "Account should exist on-chain");
    console.log("Account owner on-chain after initialization:", accountInfo.owner.toBase58());
    
    // Assert the owner is our program ID
    assert.ok(accountInfo.owner.equals(program.programId));
  });

  it("2. Mutates account data successfully because the program is the owner", async () => {
    const updatedData = new anchor.BN(100);

    const tx = await program.methods
      .updateData(updatedData)
      .accounts({
        stateAccount: stateAccount.publicKey,
      })
      .rpc();

    console.log("Update transaction signature:", tx);

    const accountState = await program.account.stateAccount.fetch(stateAccount.publicKey);
    assert.equal(accountState.data.toString(), "100");
  });

  it("3. Transfers ownership of the account to the System Program", async () => {
    const systemProgramId = anchor.web3.SystemProgram.programId;

    const tx = await program.methods
      .transferOwnership(systemProgramId)
      .accounts({
        stateAccount: stateAccount.publicKey,
        authority: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Transfer ownership transaction signature:", tx);

    // Fetch the raw account info to inspect on-chain ownership post-transfer
    const accountInfo = await provider.connection.getAccountInfo(stateAccount.publicKey);
    assert.ok(accountInfo !== null, "Account should still exist");
    console.log("Account owner on-chain after ownership transfer:", accountInfo.owner.toBase58());

    // Assert the owner is now the System Program
    assert.ok(accountInfo.owner.equals(systemProgramId));
  });

  it("4. Fails to mutate account data post-transfer because program is no longer the owner", async () => {
    const attemptedData = new anchor.BN(200);

    try {
      await program.methods
        .updateData(attemptedData)
        .accounts({
          stateAccount: stateAccount.publicKey,
          authority: provider.wallet.publicKey,
        })
        .rpc();

      assert.fail("Instruction should have failed because the program does not own the account anymore.");
    } catch (err: any) {
      console.log("Mutation attempt failed as expected!");
      console.log("Error details:", err.message);

      // Verify that the error indicates an ownership mismatch or simulation failure
      // Anchor/Solana runtime should reject this because the owner is now SystemProgram
      assert.ok(
        err.message.includes("AccountOwnedByWrongProgram") || 
        err.message.includes("custom program error") || 
        err.message.includes("ConstraintOwner") ||
        err.message.includes("failed to send transaction") ||
        err.message.includes("Account does not exist")
      );
    }
  });
});
