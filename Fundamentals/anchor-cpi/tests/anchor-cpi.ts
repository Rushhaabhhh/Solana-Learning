import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { AnchorCpi } from "../target/types/anchor_cpi";
import { Callee } from "../target/types/callee";

describe("anchor-cpi - PDA and CPI Demonstration", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const callerProgram = anchor.workspace.AnchorCpi as Program<AnchorCpi>;
  const calleeProgram = anchor.workspace.Callee as Program<Callee>;

  // Generate a keypair for the callee's data account
  const calleeData = anchor.web3.Keypair.generate();

  // Derive the caller program's PDA authority
  const [callerAuthorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("caller-authority")],
    callerProgram.programId
  );

  it("1. Initializes CalleeData account directly through the Callee program", async () => {
    const initialValue = new anchor.BN(42);

    const tx = await calleeProgram.methods
      .initializeData(initialValue)
      .accounts({
        calleeData: calleeData.publicKey,
        user: provider.wallet.publicKey,
      })
      .signers([calleeData])
      .rpc();

    console.log("Initialize CalleeData tx signature:", tx);

    // Fetch the account state to verify initialization
    const state = await calleeProgram.account.calleeData.fetch(calleeData.publicKey);
    assert.equal(state.value.toString(), "42");
  });

  it("2. Mutates CalleeData directly using user wallet as authority", async () => {
    const newValue = new anchor.BN(100);

    const tx = await calleeProgram.methods
      .setValue(newValue)
      .accounts({
        calleeData: calleeData.publicKey,
        authority: provider.wallet.publicKey,
      })
      .rpc();

    console.log("Direct mutation tx signature:", tx);

    // Verify the value updated successfully
    const state = await calleeProgram.account.calleeData.fetch(calleeData.publicKey);
    assert.equal(state.value.toString(), "100");
  });

  it("3. Mutates CalleeData via CPI from Caller program using PDA signature", async () => {
    const cpiValue = new anchor.BN(250);

    const tx = await callerProgram.methods
      .doCpiSetValue(cpiValue)
      .accounts({
        calleeData: calleeData.publicKey,
        callerAuthority: callerAuthorityPda,
        calleeProgram: calleeProgram.programId,
      })
      .rpc();

    console.log("CPI mutation tx signature:", tx);

    // Verify the value was mutated via CPI to 250
    const state = await calleeProgram.account.calleeData.fetch(calleeData.publicKey);
    assert.equal(state.value.toString(), "250");
  });
});
