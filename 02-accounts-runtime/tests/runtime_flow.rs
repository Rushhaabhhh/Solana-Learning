use accounts_runtime::{schedule_parallel_waves, Bank, SystemInstruction, Transaction};
use core_primitives::{Pubkey, LAMPORTS_PER_SOL};

#[test]
fn disjoint_transfers_can_share_a_wave_and_settle_independently() {
    let mut bank = Bank::new();
    let senders = [
        Pubkey::from_seed_label("sam"),
        Pubkey::from_seed_label("jay"),
    ];
    let recipients = [
        Pubkey::from_seed_label("lea"),
        Pubkey::from_seed_label("ari"),
    ];
    let mut transactions = Vec::new();
    for (payer, receiver) in senders.into_iter().zip(recipients) {
        bank.airdrop(payer, 2 * LAMPORTS_PER_SOL);
        transactions.push(Transaction::new(
            vec![SystemInstruction::transfer_ix(
                payer,
                receiver,
                LAMPORTS_PER_SOL,
            )],
            vec![payer],
        ));
    }
    assert_eq!(schedule_parallel_waves(&transactions), vec![vec![0, 1]]);
    for t in &transactions {
        bank.execute_transaction(t).unwrap();
    }
    for receiver in recipients {
        assert_eq!(
            bank.get_account(&receiver).unwrap().lamports,
            LAMPORTS_PER_SOL
        );
    }
}
