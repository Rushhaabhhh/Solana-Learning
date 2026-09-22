import test from "node:test";
import assert from "node:assert/strict";

import { encodeBase58, decodeBase58 } from "../src/base58.mjs";
import { encodeCompactU16, decodeCompactU16 } from "../src/compact_u16.mjs";
import {
  MAX_TX_PACKET_BYTES,
  V0_MESSAGE_PREFIX,
  serializeMessage,
  serializeTransaction,
} from "../src/transaction.mjs";
import {
  estimatePriorityFeeMicroLamports,
  getBalanceRequest,
  getLatestBlockhashRequest,
  sendTransactionRequest,
  simulateTransactionRequest,
} from "../src/rpc.mjs";

test("Base58 encodes System Program ID and round-trips arbitrary 32-byte keys", () => {
  const sysProg = new Uint8Array(32);
  assert.equal(encodeBase58(sysProg), "11111111111111111111111111111111");
  assert.deepEqual(decodeBase58("11111111111111111111111111111111"), sysProg);

  const sample = Uint8Array.from({ length: 32 }, (_, i) => (i * 37 + 11) & 0xff);
  const b58 = encodeBase58(sample);
  assert.deepEqual(decodeBase58(b58), sample);
});

test("compact-u16 encodes 1-byte, 2-byte, and 3-byte Solana wire lengths", () => {
  for (const val of [0, 1, 127, 128, 255, 16383, 16384, 65535]) {
    const enc = encodeCompactU16(val);
    const { value, bytesRead } = decodeCompactU16(enc);
    assert.equal(value, val);
    assert.equal(bytesRead, enc.length);
  }
  assert.equal(encodeCompactU16(127).length, 1);
  assert.equal(encodeCompactU16(128).length, 2);
  assert.equal(encodeCompactU16(16384).length, 3);
});

test("Versioned v0 transaction with ALT saves >1,000 bytes vs Legacy and fits under 1,232B MTU", () => {
  const mkKey = (seed) => {
    const arr = new Uint8Array(32);
    arr[0] = seed;
    arr[31] = 1;
    return arr;
  };
  const recentBlockhash = mkKey(99);
  const sig = new Uint8Array(64).fill(7);

  // Build 40-account Legacy transaction -> exceeds 1,232-byte MTU!
  const legacyKeys = Array.from({ length: 40 }, (_, i) => mkKey(i + 1));
  const legacyMsg = serializeMessage({
    version: "legacy",
    header: {
      numRequiredSignatures: 1,
      numReadonlySignedAccounts: 0,
      numReadonlyUnsignedAccounts: 1,
    },
    staticAccountKeys: legacyKeys,
    recentBlockhash,
    instructions: [
      {
        programIdIndex: 39,
        accountKeyIndexes: Array.from({ length: 39 }, (_, i) => i),
        data: new Uint8Array(32),
      },
    ],
  });
  assert.throws(
    () => serializeTransaction([sig], legacyMsg),
    /exceeds Solana MTU/
  );

  // Move 36 pool/mint accounts into an Address Lookup Table -> v0 fits easily under 1,232B!
  const v0Msg = serializeMessage({
    version: "v0",
    header: {
      numRequiredSignatures: 1,
      numReadonlySignedAccounts: 0,
      numReadonlyUnsignedAccounts: 1,
    },
    staticAccountKeys: legacyKeys.slice(0, 4),
    recentBlockhash,
    instructions: [
      {
        programIdIndex: 3,
        accountKeyIndexes: Array.from({ length: 39 }, (_, i) => i),
        data: new Uint8Array(32),
      },
    ],
    addressTableLookups: [
      {
        accountKey: mkKey(200),
        writableIndexes: Array.from({ length: 20 }, (_, i) => i),
        readonlyIndexes: Array.from({ length: 16 }, (_, i) => i + 20),
      },
    ],
  });

  assert.equal(v0Msg[0], V0_MESSAGE_PREFIX);
  const wireTx = serializeTransaction([sig], v0Msg);
  assert.ok(wireTx.length < MAX_TX_PACKET_BYTES);
  assert.ok(legacyMsg.length - v0Msg.length > 1000);
});

test("JSON-RPC 2.0 builders and P75 priority fee estimator validate inputs cleanly", () => {
  const balReq = getBalanceRequest("11111111111111111111111111111111", "finalized", 42);
  assert.equal(balReq.jsonrpc, "2.0");
  assert.equal(balReq.method, "getBalance");
  assert.equal(balReq.id, 42);

  const bhReq = getLatestBlockhashRequest("confirmed");
  assert.equal(bhReq.method, "getLatestBlockhash");

  const simReq = simulateTransactionRequest("AAAA", "confirmed", false);
  assert.equal(simReq.params[1].replaceRecentBlockhash, true);

  const sendReq = sendTransactionRequest("AAAA", { skipPreflight: true, maxRetries: 0 });
  assert.equal(sendReq.params[1].skipPreflight, true);

  assert.throws(() => getBalanceRequest("1111", "invalid_commitment"));

  const samples = [
    { slot: 1, prioritizationFee: 0 },
    { slot: 2, prioritizationFee: 5_000 },
    { slot: 3, prioritizationFee: 10_000 },
    { slot: 4, prioritizationFee: 25_000 },
    { slot: 5, prioritizationFee: 100_000 },
  ];
  assert.equal(estimatePriorityFeeMicroLamports(samples, { percentile: 75 }), 25_000);
  assert.equal(estimatePriorityFeeMicroLamports([], { minMicroLamports: 2_500 }), 2_500);
});
