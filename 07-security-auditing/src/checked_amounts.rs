use defi_protocols::{mul_div_ceil, DefiError};

/// Fee debits round up in this example. Compute the final balance before writing it.
pub fn balance_after_fee(balance: u64, amount: u64, fee_bps: u64) -> Result<u64, DefiError> {
    const BASIS_POINTS: u64 = 10_000;
    if fee_bps > BASIS_POINTS {
        return Err(DefiError::Overflow);
    }
    let fee = mul_div_ceil(amount, fee_bps, BASIS_POINTS)?;
    balance.checked_sub(fee).ok_or(DefiError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_rounding_and_balance_bounds() {
        assert_eq!(balance_after_fee(10, 1, 100), Ok(9));
        assert_eq!(balance_after_fee(10, 1, 0), Ok(10));
        assert!(balance_after_fee(0, 1, 100).is_err());
        assert!(balance_after_fee(u64::MAX, 1, 10_001).is_err());
    }
}
