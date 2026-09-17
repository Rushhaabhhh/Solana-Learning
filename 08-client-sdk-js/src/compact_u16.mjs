/**
 * Solana Wire-Format `compact-u16` Variable-Length Integer Codec.
 *
 * Encodes lengths (signatures, account keys, instructions, instruction data) in 1–3 bytes:
 * - 0x0000 .. 0x007f -> 1 byte
 * - 0x0080 .. 0x3fff -> 2 bytes
 * - 0x4000 .. 0xffff -> 3 bytes
 */

/**
 * @param {number} value
 * @returns {Uint8Array}
 */
export function encodeCompactU16(value) {
  if (!Number.isInteger(value) || value < 0 || value > 0xffff) {
    throw new RangeError(`compact-u16 out of range [0, 65535]: ${value}`);
  }
  const out = [];
  let rem = value;
  while (true) {
    let elem = rem & 0x7f;
    rem >>= 7;
    if (rem === 0) {
      out.push(elem);
      break;
    }
    elem |= 0x80;
    out.push(elem);
  }
  return Uint8Array.from(out);
}

/**
 * Decodes a compact-u16 starting at `offset` and returns `{ value, bytesRead }`.
 * @param {Uint8Array} bytes
 * @param {number} [offset=0]
 * @returns {{ value: number, bytesRead: number }}
 */
export function decodeCompactU16(bytes, offset = 0) {
  if (!(bytes instanceof Uint8Array) || !Number.isInteger(offset) || offset < 0) {
    throw new TypeError("Expected bytes and a non-negative integer offset");
  }
  let value = 0;
  let shift = 0;
  let bytesRead = 0;

  while (true) {
    if (offset + bytesRead >= bytes.length || bytesRead >= 3) {
      throw new Error("Malformed or truncated compact-u16");
    }
    const byte = bytes[offset + bytesRead];
    bytesRead++;
    value |= (byte & 0x7f) << shift;
    if ((byte & 0x80) === 0) {
      if (bytesRead > 1 && byte === 0) throw new Error("Non-canonical compact-u16");
      break;
    }
    shift += 7;
  }

  if (value > 0xffff) {
    throw new RangeError(`Decoded compact-u16 overflow: ${value}`);
  }
  return { value, bytesRead };
}
