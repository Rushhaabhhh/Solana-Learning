use core_primitives::Pubkey;
use spl_token_2022::{TokenError, TokenExtensions, TokenLedger};
#[test]
fn nontransferable_mint_preserves_balances() {
    let issuer = Pubkey::from_seed_label("issuer");
    let mint = Pubkey::from_seed_label("mint");
    let alice = Pubkey::from_seed_label("alice");
    let bob = Pubkey::from_seed_label("bob");
    let src = Pubkey::from_seed_label("alice token");
    let dst = Pubkey::from_seed_label("bob token");
    let mut ledger = TokenLedger::new();
    ledger
        .initialize_mint(
            mint,
            0,
            Some(issuer),
            None,
            TokenExtensions {
                non_transferable: true,
                ..Default::default()
            },
        )
        .unwrap();
    ledger.create_token_account(src, alice, mint).unwrap();
    ledger.create_token_account(dst, bob, mint).unwrap();
    ledger.mint_to(mint, src, issuer, 2).unwrap();
    assert_eq!(
        ledger.transfer_checked(src, mint, dst, alice, 1, 0),
        Err(TokenError::NonTransferableMint(mint))
    );
    assert_eq!(ledger.balance_of(&src), 2);
}
