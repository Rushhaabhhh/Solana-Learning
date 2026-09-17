/**
 * Pure-JS Bitcoin/Solana Base58 encoder & decoder (zero external dependencies).
 */

const ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const ALPHABET_MAP = new Map(Array.from(ALPHABET, (ch, i) => [ch, i]));

/**
 * Encodes a Uint8Array into a Solana Base58 string.
 * @param {Uint8Array} bytes
 * @returns {string}
 */
export function encodeBase58(bytes) {
  if (!(bytes instanceof Uint8Array)) {
    throw new TypeError("encodeBase58 expects a Uint8Array");
  }
  if (bytes.length === 0) return "";

  let leadingZeros = 0;
  while (leadingZeros < bytes.length && bytes[leadingZeros] === 0) {
    leadingZeros++;
  }

  const digits = [0];
  for (let i = leadingZeros; i < bytes.length; i++) {
    let carry = bytes[i];
    for (let j = 0; j < digits.length; j++) {
      carry += digits[j] << 8;
      digits[j] = carry % 58;
      carry = Math.floor(carry / 58);
    }
    while (carry > 0) {
      digits.push(carry % 58);
      carry = Math.floor(carry / 58);
    }
  }

  let out = "1".repeat(leadingZeros);
  // Skip all-zero digits if every byte was zero
  if (leadingZeros < bytes.length) {
    for (let i = digits.length - 1; i >= 0; i--) {
      out += ALPHABET[digits[i]];
    }
  }
  return out;
}

/**
 * Decodes a Base58 string into a Uint8Array.
 * @param {string} encoded
 * @returns {Uint8Array}
 */
export function decodeBase58(encoded) {
  if (typeof encoded !== "string") {
    throw new TypeError("decodeBase58 expects a string");
  }
  if (encoded.length === 0) return new Uint8Array(0);

  let leadingOnes = 0;
  while (leadingOnes < encoded.length && encoded[leadingOnes] === "1") {
    leadingOnes++;
  }

  const bytes = [0];
  for (let i = leadingOnes; i < encoded.length; i++) {
    const val = ALPHABET_MAP.get(encoded[i]);
    if (val === undefined) {
      throw new Error(`Invalid Base58 character '${encoded[i]}'`);
    }
    let carry = val;
    for (let j = 0; j < bytes.length; j++) {
      carry += bytes[j] * 58;
      bytes[j] = carry & 0xff;
      carry >>= 8;
    }
    while (carry > 0) {
      bytes.push(carry & 0xff);
      carry >>= 8;
    }
  }

  const body = leadingOnes === encoded.length ? [] : bytes.reverse();
  const out = new Uint8Array(leadingOnes + body.length);
  out.set(body, leadingOnes);
  return out;
}
