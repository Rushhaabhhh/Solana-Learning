/**
 * Solana JSON-RPC 2.0 Request Builders, Commitment Levels & Local Fee Market Estimator.
 */

export const COMMITMENT_LEVELS = Object.freeze(["processed", "confirmed", "finalized"]);

export function assertCommitment(commitment) {
  if (!COMMITMENT_LEVELS.includes(commitment)) {
    throw new Error(
      `Invalid commitment '${commitment}'. Expected one of: ${COMMITMENT_LEVELS.join(", ")}`
    );
  }
}

export function buildRpcRequest(method, params = [], id = 1) {
  return {
    jsonrpc: "2.0",
    id,
    method,
    params,
  };
}

export function getBalanceRequest(pubkeyBase58, commitment = "confirmed", id = 1) {
  assertCommitment(commitment);
  return buildRpcRequest("getBalance", [pubkeyBase58, { commitment }], id);
}

export function getLatestBlockhashRequest(commitment = "confirmed", id = 1) {
  assertCommitment(commitment);
  return buildRpcRequest("getLatestBlockhash", [{ commitment }], id);
}

export function getRecentPrioritizationFeesRequest(lockedWritableAccounts = [], id = 1) {
  return buildRpcRequest("getRecentPrioritizationFees", [lockedWritableAccounts], id);
}

export function simulateTransactionRequest(
  base64WireTx,
  commitment = "confirmed",
  sigVerify = false,
  id = 1
) {
  assertCommitment(commitment);
  return buildRpcRequest(
    "simulateTransaction",
    [
      base64WireTx,
      {
        encoding: "base64",
        commitment,
        sigVerify,
        replaceRecentBlockhash: !sigVerify,
      },
    ],
    id
  );
}

export function sendTransactionRequest(
  base64WireTx,
  { skipPreflight = false, preflightCommitment = "confirmed", maxRetries = 0 } = {},
  id = 1
) {
  assertCommitment(preflightCommitment);
  return buildRpcRequest(
    "sendTransaction",
    [
      base64WireTx,
      {
        encoding: "base64",
        skipPreflight,
        preflightCommitment,
        maxRetries,
      },
    ],
    id
  );
}

/**
 * Estimates a competitive priority fee (in micro-lamports per CU) at the requested percentile
 * (e.g., `75` for P75) from `getRecentPrioritizationFees` samples, enforcing a floor & cap.
 *
 * @param {Array<{ slot: number, prioritizationFee: number }>} samples
 * @param {object} [opts]
 * @param {number} [opts.percentile=75]
 * @param {number} [opts.minMicroLamports=1000]
 * @param {number} [opts.maxMicroLamports=5_000_000]
 * @returns {number}
 */
export function estimatePriorityFeeMicroLamports(
  samples,
  { percentile = 75, minMicroLamports = 1_000, maxMicroLamports = 5_000_000 } = {}
) {
  if (!Number.isFinite(percentile) || percentile < 0 || percentile > 100) {
    throw new RangeError("Percentile must be between 0 and 100");
  }
  if (!Number.isSafeInteger(minMicroLamports) || minMicroLamports < 0 ||
      !Number.isSafeInteger(maxMicroLamports) || maxMicroLamports < minMicroLamports) {
    throw new RangeError("Invalid priority fee bounds");
  }
  if (!Array.isArray(samples) || samples.length === 0) {
    return minMicroLamports;
  }
  const sorted = samples
    .map((sample) => sample?.prioritizationFee)
    .filter((fee) => Number.isSafeInteger(fee) && fee >= 0)
    .sort((a, b) => a - b);

  if (sorted.length === 0) {
    return minMicroLamports;
  }
  const idx = Math.min(
    sorted.length - 1,
    Math.ceil((percentile / 100) * sorted.length) - 1
  );
  return Math.max(minMicroLamports, Math.min(maxMicroLamports, sorted[Math.max(0, idx)]));
}
