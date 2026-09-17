/**
 * Solana Wire-Format Transaction Message Serializer (Legacy & Versioned `v0` with ALTs).
 *
 * Strictly validates Solana's 1,232-byte IPv6 UDP MTU packet ceiling.
 */

import { decodeBase58 } from "./base58.mjs";
import { encodeCompactU16 } from "./compact_u16.mjs";

export const MAX_TX_PACKET_BYTES = 1232;
export const V0_MESSAGE_PREFIX = 0x80;

function concatBytes(chunks) {
  const total = chunks.reduce((sum, c) => sum + c.length, 0);
  const out = new Uint8Array(total);
  let pos = 0;
  for (const chunk of chunks) {
    out.set(chunk, pos);
    pos += chunk.length;
  }
  return out;
}

function toU8Bytes(values) {
  if (Array.from(values).some((value) => !Number.isInteger(value) || value < 0 || value > 255)) {
    throw new RangeError("Expected unsigned byte values");
  }
  return Uint8Array.from(values);
}

function toPubkeyBytes(key) {
  const raw = typeof key === "string" ? decodeBase58(key) : key;
  if (!(raw instanceof Uint8Array) || raw.length !== 32) {
    throw new Error(`Expected 32-byte pubkey/blockhash, got ${raw?.length}`);
  }
  return raw;
}

/**
 * Serializes a compiled Solana message (Legacy or Versioned `v0`).
 *
 * @param {object} msg
 * @param {"legacy" | "v0"} [msg.version="legacy"]
 * @param {{ numRequiredSignatures: number, numReadonlySignedAccounts: number, numReadonlyUnsignedAccounts: number }} msg.header
 * @param {Array<string | Uint8Array>} msg.staticAccountKeys
 * @param {string | Uint8Array} msg.recentBlockhash
 * @param {Array<{ programIdIndex: number, accountKeyIndexes: number[], data: Uint8Array }>} msg.instructions
 * @param {Array<{ accountKey: string | Uint8Array, writableIndexes: number[], readonlyIndexes: number[] }>} [msg.addressTableLookups=[]]
 * @returns {Uint8Array}
 */
export function serializeMessage(msg) {
  const version = msg.version ?? "legacy";
  const parts = [];

  if (version === "v0") {
    parts.push(Uint8Array.from([V0_MESSAGE_PREFIX]));
  } else if (version !== "legacy") {
    throw new Error(`Unsupported transaction version: ${version}`);
  }

  parts.push(
    toU8Bytes([
      msg.header.numRequiredSignatures,
      msg.header.numReadonlySignedAccounts,
      msg.header.numReadonlyUnsignedAccounts,
    ])
  );

  parts.push(encodeCompactU16(msg.staticAccountKeys.length));
  for (const key of msg.staticAccountKeys) {
    parts.push(toPubkeyBytes(key));
  }

  parts.push(toPubkeyBytes(msg.recentBlockhash));

  parts.push(encodeCompactU16(msg.instructions.length));
  for (const ix of msg.instructions) {
    parts.push(toU8Bytes([ix.programIdIndex]));
    parts.push(encodeCompactU16(ix.accountKeyIndexes.length));
    parts.push(toU8Bytes(ix.accountKeyIndexes));
    parts.push(encodeCompactU16(ix.data.length));
    parts.push(ix.data);
  }

  if (version === "v0") {
    const lookups = msg.addressTableLookups ?? [];
    parts.push(encodeCompactU16(lookups.length));
    for (const alt of lookups) {
      parts.push(toPubkeyBytes(alt.accountKey));
      parts.push(encodeCompactU16(alt.writableIndexes.length));
      parts.push(toU8Bytes(alt.writableIndexes));
      parts.push(encodeCompactU16(alt.readonlyIndexes.length));
      parts.push(toU8Bytes(alt.readonlyIndexes));
    }
  }

  return concatBytes(parts);
}

/**
 * Wraps signatures + serialized message into a wire-ready Solana transaction packet
 * and asserts it does not exceed Solana's 1,232-byte MTU.
 *
 * @param {Uint8Array[]} signatures - Array of 64-byte Ed25519 signatures
 * @param {Uint8Array} serializedMessage
 * @returns {Uint8Array}
 */
export function serializeTransaction(signatures, serializedMessage) {
  for (const sig of signatures) {
    if (!(sig instanceof Uint8Array) || sig.length !== 64) {
      throw new Error("Each Ed25519 signature must be exactly 64 bytes");
    }
  }
  const wire = concatBytes([
    encodeCompactU16(signatures.length),
    ...signatures,
    serializedMessage,
  ]);
  if (wire.length > MAX_TX_PACKET_BYTES) {
    throw new RangeError(
      `Serialized transaction (${wire.length}B) exceeds Solana MTU (${MAX_TX_PACKET_BYTES}B)`
    );
  }
  return wire;
}
