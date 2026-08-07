//! Full SPL Token & Token-2022 Instruction Processor.

use crate::ata::derive_associated_token_address;
use crate::state::{AccountState, Mint, TokenAccount, TokenExtensions, TOKEN_2022_PROGRAM_ID};
use core_primitives::Pubkey;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenError {
    MintAlreadyExists(Pubkey),
    MintNotFound(Pubkey),
    AccountAlreadyExists(Pubkey),
    AccountNotFound(Pubkey),
    MintMismatch { expected: Pubkey, actual: Pubkey },
    DecimalsMismatch { expected: u8, provided: u8 },
    UnauthorizedAuthority,
    InsufficientFunds { needed: u64, available: u64 },
    InsufficientDelegatedAllowance { needed: u64, remaining: u64 },
    AccountFrozen(Pubkey),
    NonTransferableMint(Pubkey),
    NonZeroBalanceOnClose(u64),
    Overflow,
}

/// In-memory SPL Token / Token-2022 ledger used by Tracks 04 and 06 (DeFi).
#[derive(Clone, Debug, Default)]
pub struct TokenLedger {
    pub mints: HashMap<Pubkey, Mint>,
    pub token_accounts: HashMap<Pubkey, TokenAccount>,
}

impl TokenLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize_mint(
        &mut self,
        mint_key: Pubkey,
        decimals: u8,
        mint_authority: Option<Pubkey>,
        freeze_authority: Option<Pubkey>,
        extensions: TokenExtensions,
    ) -> Result<(), TokenError> {
        if self.mints.contains_key(&mint_key) {
            return Err(TokenError::MintAlreadyExists(mint_key));
        }
        self.mints.insert(
            mint_key,
            Mint {
                mint_authority,
                supply: 0,
                decimals,
                is_initialized: true,
                freeze_authority,
                extensions,
                withheld_amount: 0,
            },
        );
        Ok(())
    }

    pub fn create_ata(&mut self, owner: Pubkey, mint: Pubkey) -> Result<Pubkey, TokenError> {
        if !self.mints.contains_key(&mint) {
            return Err(TokenError::MintNotFound(mint));
        }
        let (ata_key, _bump) =
            derive_associated_token_address(&owner, &mint, &TOKEN_2022_PROGRAM_ID)
                .map_err(|_| TokenError::Overflow)?;
        if self.token_accounts.contains_key(&ata_key) {
            return Err(TokenError::AccountAlreadyExists(ata_key));
        }
        self.token_accounts.insert(
            ata_key,
            TokenAccount {
                mint,
                owner,
                amount: 0,
                delegate: None,
                delegated_amount: 0,
                state: AccountState::Initialized,
                close_authority: Some(owner),
                withheld_fee: 0,
            },
        );
        Ok(ata_key)
    }

    pub fn create_token_account(
        &mut self,
        account_key: Pubkey,
        owner: Pubkey,
        mint: Pubkey,
    ) -> Result<(), TokenError> {
        if !self.mints.contains_key(&mint) {
            return Err(TokenError::MintNotFound(mint));
        }
        if self.token_accounts.contains_key(&account_key) {
            return Err(TokenError::AccountAlreadyExists(account_key));
        }
        self.token_accounts.insert(
            account_key,
            TokenAccount {
                mint,
                owner,
                amount: 0,
                delegate: None,
                delegated_amount: 0,
                state: AccountState::Initialized,
                close_authority: Some(owner),
                withheld_fee: 0,
            },
        );
        Ok(())
    }

    pub fn mint_to(
        &mut self,
        mint_key: Pubkey,
        dest_account: Pubkey,
        authority: Pubkey,
        amount: u64,
    ) -> Result<(), TokenError> {
        let mint = self
            .mints
            .get_mut(&mint_key)
            .ok_or(TokenError::MintNotFound(mint_key))?;
        if mint.mint_authority != Some(authority) {
            return Err(TokenError::UnauthorizedAuthority);
        }
        let dest = self
            .token_accounts
            .get_mut(&dest_account)
            .ok_or(TokenError::AccountNotFound(dest_account))?;
        if dest.mint != mint_key {
            return Err(TokenError::MintMismatch {
                expected: mint_key,
                actual: dest.mint,
            });
        }
        if dest.state == AccountState::Frozen {
            return Err(TokenError::AccountFrozen(dest_account));
        }
        mint.supply = mint
            .supply
            .checked_add(amount)
            .ok_or(TokenError::Overflow)?;
        dest.amount = dest
            .amount
            .checked_add(amount)
            .ok_or(TokenError::Overflow)?;
        Ok(())
    }

    pub fn freeze_account(
        &mut self,
        account_key: Pubkey,
        mint_key: Pubkey,
        authority: Pubkey,
    ) -> Result<(), TokenError> {
        let mint = self
            .mints
            .get(&mint_key)
            .ok_or(TokenError::MintNotFound(mint_key))?;
        if mint.freeze_authority != Some(authority) {
            return Err(TokenError::UnauthorizedAuthority);
        }
        let acc = self
            .token_accounts
            .get_mut(&account_key)
            .ok_or(TokenError::AccountNotFound(account_key))?;
        acc.state = AccountState::Frozen;
        Ok(())
    }

    pub fn thaw_account(
        &mut self,
        account_key: Pubkey,
        mint_key: Pubkey,
        authority: Pubkey,
    ) -> Result<(), TokenError> {
        let mint = self
            .mints
            .get(&mint_key)
            .ok_or(TokenError::MintNotFound(mint_key))?;
        if mint.freeze_authority != Some(authority) {
            return Err(TokenError::UnauthorizedAuthority);
        }
        let acc = self
            .token_accounts
            .get_mut(&account_key)
            .ok_or(TokenError::AccountNotFound(account_key))?;
        acc.state = AccountState::Initialized;
        Ok(())
    }

    pub fn balance_of(&self, account_key: &Pubkey) -> u64 {
        self.token_accounts
            .get(account_key)
            .map(|a| a.amount)
            .unwrap_or(0)
    }
}
