import { readFile } from "fs/promises";
import os from "os";
import path from "path";
import {
    address,
    createSolanaRpc,
    createSolanaRpcSubscriptions,
    createKeyPairSignerFromBytes,
    createTransactionMessage,
    setTransactionMessageFeePayer,
    setTransactionMessageLifetimeUsingBlockhash,
    appendTransactionMessageInstruction,
    signTransactionMessageWithSigners,
    getSignatureFromTransaction,
    assertIsTransactionWithBlockhashLifetime,
    sendAndConfirmTransactionFactory
} from "@solana/kit";
import { getTransferSolInstruction } from "@solana-program/system";

// Standard constant: 1 SOL = 1,000,000,000 Lamports
const LAMPORTS_PER_SOL = 1_000_000_000;

(async () => {
    // 1. Load the Keypair from SOLANA_KEYPAIR_PATH or ~/.config/solana/id.json
    const keypairPath =
        process.env.SOLANA_KEYPAIR_PATH ?? path.join(os.homedir(), ".config", "solana", "id.json");
    const secretKeyData = await readFile(keypairPath, "utf8");
    const secretKeyBytes = new Uint8Array(JSON.parse(secretKeyData));

    // Create the signer object from the bytes
    const myKeyPair = await createKeyPairSignerFromBytes(secretKeyBytes);
    const myAddress = myKeyPair.address;

    // 2. Setup Network Connections
    // We create separate clients for standard calls (HTTP) and confirmations (WebSockets)
    const rpc = createSolanaRpc("https://api.devnet.solana.com");
    const rpcSubscriptions = createSolanaRpcSubscriptions("wss://api.devnet.solana.com");

    // 3. Fetch Account Info & Balance
    const rpcResponse = await rpc.getAccountInfo(myAddress).send();
    console.log("Context slot : ", rpcResponse.context.slot);

    // In the new SDK, lamports are returned as a BigInt.
    // We default to 0n in case the account doesn't exist yet.
    const balanceLamports = rpcResponse.value?.lamports ?? 0n;

    const solAmount = Number(balanceLamports) / LAMPORTS_PER_SOL;
    console.log("Account balance is", solAmount, "SOL");

    // 4. Create the Transfer Instruction
    const destinationAddress = process.env.SOLANA_ADDRESS;
    if (!destinationAddress) {
        throw new Error("Environment variable SOLANA_ADDRESS is not defined in your environment or .env file.");
    }

    const transferSolInstruction = getTransferSolInstruction({
        amount: 10_000_000n, // 0.01 SOL expressed purely in Lamports (must be BigInt: notice the 'n')
        source: myKeyPair,
        destination: address(destinationAddress)
    });

    // 5. Build the Transaction Message
    const { value: latestBlockhash } = await rpc.getLatestBlockhash().send();

    // Step A: Initialize
    const txMessage_empty = createTransactionMessage({ version: 0 });

    // Step B: Set Fee Payer
    const txMessage_withPayer = setTransactionMessageFeePayer(myKeyPair.address, txMessage_empty);

    // Step C: Set Blockhash. Returns a new type: TransactionMessageWithBlockhashLifetime
    const txMessage_withLifetime = setTransactionMessageLifetimeUsingBlockhash(latestBlockhash, txMessage_withPayer);

    // Step D: Attach Instruction. Returns the final typed message ready for signing
    const txMessage_final = appendTransactionMessageInstruction(transferSolInstruction, txMessage_withLifetime);

    // 6. Sign the Transaction
    const signedTransaction = await signTransactionMessageWithSigners(txMessage_final);
    console.log("Signature :", getSignatureFromTransaction(signedTransaction));
    assertIsTransactionWithBlockhashLifetime(signedTransaction);

    // 7. Send and Confirm
    const sendAndConfirm = sendAndConfirmTransactionFactory({ rpc, rpcSubscriptions });

    await sendAndConfirm(signedTransaction, { commitment: "confirmed" });
    console.log("Transaction sent and confirmed!");

})();
