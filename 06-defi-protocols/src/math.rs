//! Checked `u128` fixed-point DeFi math with explicit protocol-safe rounding directions.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefiError {
    ZeroAmount,
    DivisionByZero,
    Overflow,
    SlippageExceeded { expected_min: u64, actual: u64 },
    InsufficientLiquidity,
    Unauthorized,
    NotFound,
    AlreadyExists,
    HealthFactorTooLow { hf_bps: u64 },
    PositionHealthy { hf_bps: u64 },
    OracleStale { age_secs: i64, max_age_secs: i64 },
    OracleConfidenceTooWide { conf_bps: u64, max_conf_bps: u64 },
    OraclePriceDeviation { dev_bps: u64, max_dev_bps: u64 },
    OracleInvalidPrice,
    Token(spl_token_2022::TokenError),
}

impl From<spl_token_2022::TokenError> for DefiError {
    fn from(value: spl_token_2022::TokenError) -> Self {
        Self::Token(value)
    }
}

/// Computes `floor(a * b / denom)` safely in `u128`.
/// Always use `floor` for outputs leaving a protocol (swaps, withdrawals, rewards, borrow limits).
pub fn mul_div_floor(a: u64, b: u64, denom: u64) -> Result<u64, DefiError> {
    if denom == 0 {
        return Err(DefiError::DivisionByZero);
    }
    let res = (a as u128)
        .checked_mul(b as u128)
        .ok_or(DefiError::Overflow)?
        / (denom as u128);
    u64::try_from(res).map_err(|_| DefiError::Overflow)
}

/// Computes `ceil(a * b / denom)` safely in `u128`.
/// Always use `ceil` for amounts owed TO a protocol (fees, required deposits, debt repayments).
pub fn mul_div_ceil(a: u64, b: u64, denom: u64) -> Result<u64, DefiError> {
    if denom == 0 {
        return Err(DefiError::DivisionByZero);
    }
    let prod = (a as u128)
        .checked_mul(b as u128)
        .ok_or(DefiError::Overflow)?;
    let res = prod.div_ceil(denom as u128);
    u64::try_from(res).map_err(|_| DefiError::Overflow)
}

/// Exact integer square root `floor(sqrt(n))` using Newton-Raphson iteration.
pub fn isqrt_u128(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut x0 = 1u128 << ((128 - n.leading_zeros()).div_ceil(2));
    loop {
        let x1 = (x0 + n / x0) >> 1;
        if x1 >= x0 {
            return x0;
        }
        x0 = x1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn performs_checked_rounding_and_exact_integer_sqrt() {
        assert_eq!(mul_div_floor(10, 1, 3).unwrap(), 3);
        assert_eq!(mul_div_ceil(10, 1, 3).unwrap(), 4);
        assert_eq!(mul_div_ceil(9, 1, 3).unwrap(), 3);
        assert_eq!(mul_div_floor(1, 1, 0), Err(DefiError::DivisionByZero));

        assert_eq!(isqrt_u128(0), 0);
        assert_eq!(isqrt_u128(1), 1);
        assert_eq!(isqrt_u128(100), 10);
        assert_eq!(isqrt_u128(99), 9);
        assert_eq!(isqrt_u128(1_000_000_000_000), 1_000_000);
    }
}
