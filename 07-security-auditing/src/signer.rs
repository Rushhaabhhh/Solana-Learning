use core_primitives::Pubkey;

/// Verify that the expected role signed according to the transaction runtime.
pub fn is_authorized_signer(expected: Pubkey, actual: Pubkey, signed: bool) -> bool {
    expected == actual && signed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_both_identity_and_signature() {
        let authority = Pubkey::from_seed_label("authority");
        let other = Pubkey::from_seed_label("other");
        assert!(is_authorized_signer(authority, authority, true));
        assert!(!is_authorized_signer(authority, authority, false));
        assert!(!is_authorized_signer(authority, other, true));
    }
}
