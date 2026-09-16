use core_primitives::Pubkey;

/// Validate the roles and calculate both balances before applying either write.
pub fn transfer_balances(
    source: Pubkey,
    destination: Pubkey,
    debit: u64,
    credit: u64,
    amount: u64,
) -> Option<(u64, u64)> {
    if source == destination {
        return None;
    }
    Some((debit.checked_sub(amount)?, credit.checked_add(amount)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_distinct_keys_and_conservation() {
        let source = Pubkey::from_seed_label("source");
        let destination = Pubkey::from_seed_label("destination");
        assert_eq!(
            transfer_balances(source, destination, 10, 3, 4),
            Some((6, 7))
        );
        assert_eq!(transfer_balances(source, source, 10, 10, 4), None);
        assert_eq!(transfer_balances(source, destination, 10, 3, 11), None);
    }
}
