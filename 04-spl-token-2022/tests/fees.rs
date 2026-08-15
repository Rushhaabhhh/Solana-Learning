use core_primitives::Pubkey;
use spl_token_2022::{TokenExtensions, TokenLedger, TransferFeeConfig};
#[test]
fn multi_user_transfers_collect_fees_without_changing_supply() {
    let mint = Pubkey::from_seed_label("mint");
    let owner = Pubkey::from_seed_label("owner");
    let user_b = Pubkey::from_seed_label("user b");
    let user_c = Pubkey::from_seed_label("user c");
    let mut ledger = TokenLedger::new();
    let fee = TransferFeeConfig {
        fee_basis_points: 100,
        maximum_fee: 20,
        withdraw_withheld_authority: Some(owner),
    };
    ledger
        .initialize_mint(
            mint,
            2,
            Some(owner),
            None,
            TokenExtensions {
                transfer_fee: Some(fee),
                ..Default::default()
            },
        )
        .unwrap();
    let a = ledger.create_ata(owner, mint).unwrap();
    let b = ledger.create_ata(user_b, mint).unwrap();
    let c = ledger.create_ata(user_c, mint).unwrap();
    ledger.mint_to(mint, a, owner, 500).unwrap();
    assert_eq!(
        ledger.transfer_checked(a, mint, b, owner, 250, 2).unwrap(),
        (247, 3)
    );
    assert_eq!(
        ledger.transfer_checked(b, mint, c, user_b, 100, 2).unwrap(),
        (99, 1)
    );
    assert_eq!(
        ledger
            .harvest_withheld_tokens_to_mint(mint, &[b, c, b])
            .unwrap(),
        4
    );
    assert_eq!(
        ledger
            .withdraw_withheld_tokens_from_mint(mint, a, owner)
            .unwrap(),
        4
    );
    assert_eq!(
        ledger.balance_of(&a) + ledger.balance_of(&b) + ledger.balance_of(&c),
        500
    );
}
