use accounts_runtime::Account;
use core_primitives::Pubkey;

pub fn validate_account<'a>(
    account: &'a Account,
    owner: Pubkey,
    discriminator: &[u8; 8],
    payload_len: usize,
) -> Option<&'a [u8]> {
    if account.owner != owner {
        return None;
    }
    let payload = account.data.strip_prefix(discriminator)?;
    (payload.len() == payload_len).then_some(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_owner_type_and_layout() {
        let owner = Pubkey::from_seed_label("program");
        let mut account = Account::new(10, 9, owner);
        account.data[..8].copy_from_slice(b"example!");
        assert_eq!(
            validate_account(&account, owner, b"example!", 1),
            Some(&[0][..])
        );
        assert!(validate_account(&account, owner, b"example!", 2).is_none());
        assert!(validate_account(&account, owner, b"another!", 1).is_none());
        assert!(validate_account(&account, Pubkey::SYSTEM_PROGRAM_ID, b"example!", 1).is_none());
    }
}
