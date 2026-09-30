//! Trustless PDA Escrow Vault (`make`, `take`, `cancel`) backed by `spl-token-2022::TokenLedger`.

use crate::math::DefiError;
use core_primitives::Pubkey;
use pda_cpi_engine::find_program_address;
use spl_token_2022::TokenLedger;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EscrowOffer {
    pub seed_id: u64,
    pub maker: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub deposit_a: u64,
    pub receive_b: u64,
    pub vault_authority_pda: Pubkey,
    pub vault_token_account: Pubkey,
    pub bump: u8,
}

pub struct EscrowEngine {
    pub program_id: Pubkey,
    pub offers: HashMap<Pubkey, EscrowOffer>,
    vault_rent: u64,
    rent_balances: HashMap<Pubkey, u64>,
}

impl EscrowEngine {
    pub fn new(program_id: Pubkey) -> Self {
        Self::with_vault_rent(program_id, 0, HashMap::new())
    }

    /// Enables a simulated lamport reserve for each escrow vault.
    pub fn with_vault_rent(
        program_id: Pubkey,
        vault_rent: u64,
        rent_balances: HashMap<Pubkey, u64>,
    ) -> Self {
        Self {
            program_id,
            offers: HashMap::new(),
            vault_rent,
            rent_balances,
        }
    }

    pub fn rent_balance(&self, payer: &Pubkey) -> u64 {
        self.rent_balances.get(payer).copied().unwrap_or_default()
    }

    /// Maker locks `deposit_a` of `mint_a` inside a PDA-owned vault in exchange for `receive_b` of `mint_b`.
    #[allow(clippy::too_many_arguments)]
    pub fn make(
        &mut self,
        original: &mut TokenLedger,
        seed_id: u64,
        maker: Pubkey,
        maker_ata_a: Pubkey,
        mint_a: Pubkey,
        mint_b: Pubkey,
        deposit_a: u64,
        receive_b: u64,
    ) -> Result<Pubkey, DefiError> {
        if deposit_a == 0 || receive_b == 0 {
            return Err(DefiError::ZeroAmount);
        }
        let remaining_rent = self
            .rent_balance(&maker)
            .checked_sub(self.vault_rent)
            .ok_or(DefiError::InsufficientLiquidity)?;
        let seed_bytes = seed_id.to_le_bytes();
        let (escrow_pda, bump) =
            find_program_address(&[b"escrow", &maker.0, &seed_bytes], &self.program_id)
                .map_err(|_| DefiError::Overflow)?;
        if self.offers.contains_key(&escrow_pda) {
            return Err(DefiError::AlreadyExists);
        }

        let (vault_account, _) = find_program_address(&[b"vault", &escrow_pda.0], &self.program_id)
            .map_err(|_| DefiError::Overflow)?;

        let mut staged = original.clone();
        let ledger = &mut staged;
        if [mint_a, mint_b].iter().any(|mint| {
            ledger
                .mints
                .get(mint)
                .is_none_or(|m| m.extensions.transfer_fee.is_some())
        }) {
            return Err(DefiError::Unauthorized);
        }
        ledger.create_token_account(vault_account, escrow_pda, mint_a)?;
        let dec_a = ledger
            .mints
            .get(&mint_a)
            .ok_or(DefiError::NotFound)?
            .decimals;
        ledger.transfer_checked(maker_ata_a, mint_a, vault_account, maker, deposit_a, dec_a)?;

        *original = staged;
        if self.vault_rent != 0 {
            self.rent_balances.insert(maker, remaining_rent);
        }
        self.offers.insert(
            escrow_pda,
            EscrowOffer {
                seed_id,
                maker,
                mint_a,
                mint_b,
                deposit_a,
                receive_b,
                vault_authority_pda: escrow_pda,
                vault_token_account: vault_account,
                bump,
            },
        );
        Ok(escrow_pda)
    }

    /// Taker atomically sends `receive_b` of `mint_b` to Maker and receives `deposit_a` from the PDA vault.
    pub fn take(
        &mut self,
        original: &mut TokenLedger,
        escrow_pda: Pubkey,
        taker: Pubkey,
        taker_ata_a: Pubkey,
        taker_ata_b: Pubkey,
        maker_ata_b: Pubkey,
    ) -> Result<(), DefiError> {
        let offer = self
            .offers
            .get(&escrow_pda)
            .ok_or(DefiError::NotFound)?
            .clone();

        let mut staged = original.clone();
        let ledger = &mut staged;
        let dec_a = ledger
            .mints
            .get(&offer.mint_a)
            .ok_or(DefiError::NotFound)?
            .decimals;
        let dec_b = ledger
            .mints
            .get(&offer.mint_b)
            .ok_or(DefiError::NotFound)?
            .decimals;
        if ledger
            .token_accounts
            .get(&maker_ata_b)
            .is_none_or(|account| account.owner != offer.maker)
        {
            return Err(DefiError::Unauthorized);
        }

        // 1. Taker pays Maker in Mint B
        ledger.transfer_checked(
            taker_ata_b,
            offer.mint_b,
            maker_ata_b,
            taker,
            offer.receive_b,
            dec_b,
        )?;

        // 2. Escrow PDA signs (`invoke_signed`) to release Mint A from vault to Taker
        ledger.transfer_checked(
            offer.vault_token_account,
            offer.mint_a,
            taker_ata_a,
            offer.vault_authority_pda,
            offer.deposit_a,
            dec_a,
        )?;

        // 3. Close escrow state
        self.finish_offer(staged, original, escrow_pda, &offer)?;
        Ok(())
    }

    /// Only the original Maker may cancel an open offer and reclaim their escrowed Mint A.
    pub fn cancel(
        &mut self,
        original: &mut TokenLedger,
        escrow_pda: Pubkey,
        caller: Pubkey,
        maker_ata_a: Pubkey,
    ) -> Result<(), DefiError> {
        let offer = self
            .offers
            .get(&escrow_pda)
            .ok_or(DefiError::NotFound)?
            .clone();
        if offer.maker != caller
            || original
                .token_accounts
                .get(&maker_ata_a)
                .is_none_or(|account| account.owner != offer.maker)
        {
            return Err(DefiError::Unauthorized);
        }

        let mut staged = original.clone();
        let ledger = &mut staged;
        let dec_a = ledger
            .mints
            .get(&offer.mint_a)
            .ok_or(DefiError::NotFound)?
            .decimals;
        ledger.transfer_checked(
            offer.vault_token_account,
            offer.mint_a,
            maker_ata_a,
            offer.vault_authority_pda,
            offer.deposit_a,
            dec_a,
        )?;
        self.finish_offer(staged, original, escrow_pda, &offer)?;
        Ok(())
    }

    fn finish_offer(
        &mut self,
        mut staged: TokenLedger,
        original: &mut TokenLedger,
        escrow_pda: Pubkey,
        offer: &EscrowOffer,
    ) -> Result<(), DefiError> {
        if staged.balance_of(&offer.vault_token_account) != 0 {
            return Err(DefiError::Unauthorized);
        }
        let refund_balance = self
            .rent_balance(&offer.maker)
            .checked_add(self.vault_rent)
            .ok_or(DefiError::Overflow)?;
        staged.token_accounts.remove(&offer.vault_token_account);
        *original = staged;
        if self.vault_rent != 0 {
            self.rent_balances.insert(offer.maker, refund_balance);
        }
        self.offers.remove(&escrow_pda);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spl_token_2022::TokenExtensions;

    #[test]
    fn executes_atomic_escrow_make_take_and_maker_only_cancel() {
        let mut ledger = TokenLedger::new();
        let admin = Pubkey::from_seed_label("admin");
        let maker = Pubkey::from_seed_label("maker");
        let taker = Pubkey::from_seed_label("taker");
        let mint_a = Pubkey::from_seed_label("sol_wrapped");
        let mint_b = Pubkey::from_seed_label("usdc");

        ledger
            .initialize_mint(mint_a, 9, Some(admin), None, TokenExtensions::default())
            .unwrap();
        ledger
            .initialize_mint(mint_b, 6, Some(admin), None, TokenExtensions::default())
            .unwrap();

        let maker_a = ledger.create_ata(maker, mint_a).unwrap();
        let maker_b = ledger.create_ata(maker, mint_b).unwrap();
        let taker_a = ledger.create_ata(taker, mint_a).unwrap();
        let taker_b = ledger.create_ata(taker, mint_b).unwrap();

        ledger.mint_to(mint_a, maker_a, admin, 1_000).unwrap();
        ledger.mint_to(mint_b, taker_b, admin, 50_000).unwrap();

        let mut engine = EscrowEngine::with_vault_rent(
            Pubkey::from_seed_label("escrow_prog"),
            100,
            HashMap::from([(maker, 100)]),
        );
        let pda1 = engine
            .make(&mut ledger, 1, maker, maker_a, mint_a, mint_b, 400, 20_000)
            .unwrap();
        assert_eq!(ledger.balance_of(&maker_a), 600);
        assert_eq!(engine.rent_balance(&maker), 0);

        // Unauthorized cancel rejected
        assert_eq!(
            engine.cancel(&mut ledger, pda1, taker, maker_a),
            Err(DefiError::Unauthorized)
        );

        // Taker completes swap atomically
        engine
            .take(&mut ledger, pda1, taker, taker_a, taker_b, maker_b)
            .unwrap();
        assert_eq!(ledger.balance_of(&taker_a), 400);
        assert_eq!(ledger.balance_of(&maker_b), 20_000);
        assert_eq!(ledger.balance_of(&taker_b), 30_000);
        assert!(!engine.offers.contains_key(&pda1));
        assert_eq!(engine.rent_balance(&maker), 100);

        // Second offer cancelled cleanly by Maker
        let pda2 = engine
            .make(&mut ledger, 2, maker, maker_a, mint_a, mint_b, 600, 30_000)
            .unwrap();
        assert_eq!(ledger.balance_of(&maker_a), 0);
        assert_eq!(engine.rent_balance(&maker), 0);
        engine.cancel(&mut ledger, pda2, maker, maker_a).unwrap();
        assert_eq!(engine.rent_balance(&maker), 100);
        assert_eq!(ledger.balance_of(&maker_a), 600);
    }
}
