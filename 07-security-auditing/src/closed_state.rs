use accounts_runtime::Account;
use core_primitives::Pubkey;
use pda_cpi_engine::CLOSED_ACCOUNT_DISCRIMINATOR;

/// Checks the representation emitted by the local account-closing simulator.
pub fn is_closed(account: &Account) -> bool {
    let cleared = match account.data.get(..8) {
        Some(_) => account
            .data
            .strip_prefix(&CLOSED_ACCOUNT_DISCRIMINATOR)
            .is_some_and(|payload| payload.iter().all(|byte| *byte == 0)),
        None => account.data_is_zeroed(),
    };
    account.owner == Pubkey::SYSTEM_PROGRAM_ID
        && account.lamports == 0
        && !account.executable
        && cleared
}

#[cfg(test)]
mod tests {
    use super::*;
    use pda_cpi_engine::close_account_safely;
    use std::collections::HashMap;

    #[test]
    fn close_clears_payload_and_conserves_lamports() {
        let mut store = HashMap::new();
        let program = Pubkey::from_seed_label("program");
        let vault = Pubkey::from_seed_label("vault");
        let recipient = Pubkey::from_seed_label("recipient");
        let mut account = Account::new(25, 12, program);
        account.data.fill(7);
        assert!(!is_closed(&account));
        store.insert(vault, account);
        store.insert(recipient, Account::new(5, 0, Pubkey::SYSTEM_PROGRAM_ID));
        close_account_safely(&mut store, program, vault, recipient).unwrap();
        assert!(is_closed(&store[&vault]));
        assert_eq!(store[&recipient].lamports, 30);
    }
}
