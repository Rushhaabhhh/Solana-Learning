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

    pub fn approve(
        &mut self,
        source_account: Pubkey,
        owner: Pubkey,
        delegate: Pubkey,
        amount: u64,
    ) -> Result<(), TokenError> {
        let acc = self
            .token_accounts
            .get_mut(&source_account)
            .ok_or(TokenError::AccountNotFound(source_account))?;
        if acc.owner != owner {
            return Err(TokenError::UnauthorizedAuthority);
        }
        if acc.state == AccountState::Frozen {
            return Err(TokenError::AccountFrozen(source_account));
        }
        acc.delegate = Some(delegate);
        acc.delegated_amount = amount;
        Ok(())
    }

    pub fn revoke(&mut self, source_account: Pubkey, owner: Pubkey) -> Result<(), TokenError> {
        let acc = self
            .token_accounts
            .get_mut(&source_account)
            .ok_or(TokenError::AccountNotFound(source_account))?;
        if acc.owner != owner {
            return Err(TokenError::UnauthorizedAuthority);
        }
        acc.delegate = None;
        acc.delegated_amount = 0;
        Ok(())
    }

    pub fn transfer_checked(
        &mut self,
        source_key: Pubkey,
        mint_key: Pubkey,
        dest_key: Pubkey,
        authority: Pubkey,
        amount: u64,
        decimals: u8,
    ) -> Result<(u64, u64), TokenError> {
        let mint = self
            .mints
            .get(&mint_key)
            .ok_or(TokenError::MintNotFound(mint_key))?
            .clone();

        if mint.decimals != decimals {
            return Err(TokenError::DecimalsMismatch {
                expected: mint.decimals,
                provided: decimals,
            });
        }
        if mint.extensions.non_transferable {
            return Err(TokenError::NonTransferableMint(mint_key));
        }

        let source = self
            .token_accounts
            .get(&source_key)
            .ok_or(TokenError::AccountNotFound(source_key))?
            .clone();
        let dest = self
            .token_accounts
            .get(&dest_key)
            .ok_or(TokenError::AccountNotFound(dest_key))?
            .clone();

        if source.mint != mint_key {
            return Err(TokenError::MintMismatch {
                expected: mint_key,
                actual: source.mint,
            });
        }
        if dest.mint != mint_key {
            return Err(TokenError::MintMismatch {
                expected: mint_key,
                actual: dest.mint,
            });
        }
        if source.state == AccountState::Frozen {
            return Err(TokenError::AccountFrozen(source_key));
        }
        if dest.state == AccountState::Frozen {
            return Err(TokenError::AccountFrozen(dest_key));
        }

        // Authority check: owner OR permanent_delegate OR approved delegate
        let is_owner = source.owner == authority;
        let is_permanent_delegate = mint.extensions.permanent_delegate == Some(authority);
        let is_delegate = source.delegate == Some(authority);
        if !is_owner && !is_permanent_delegate && !is_delegate {
            return Err(TokenError::UnauthorizedAuthority);
        }
        if !is_owner && !is_permanent_delegate && source.delegated_amount < amount {
            return Err(TokenError::InsufficientDelegatedAllowance {
                needed: amount,
                remaining: source.delegated_amount,
            });
        }
        if source.amount < amount {
            return Err(TokenError::InsufficientFunds {
                needed: amount,
                available: source.amount,
            });
        }

        let fee = mint
            .extensions
            .transfer_fee
            .as_ref()
            .map(|cfg| cfg.calculate_fee(amount))
            .unwrap_or(0);
        let net_amount = amount - fee;

        if source_key == dest_key {
            return Ok((amount, 0));
        }
        let new_amount = dest
            .amount
            .checked_add(net_amount)
            .ok_or(TokenError::Overflow)?;
        let new_withheld = dest
            .withheld_fee
            .checked_add(fee)
            .ok_or(TokenError::Overflow)?;
        {
            let src_mut = self.token_accounts.get_mut(&source_key).unwrap();
            src_mut.amount -= amount;
            if !is_owner && !is_permanent_delegate {
                src_mut.delegated_amount -= amount;
                if src_mut.delegated_amount == 0 {
                    src_mut.delegate = None;
                }
            }
        }
        {
            let dst_mut = self.token_accounts.get_mut(&dest_key).unwrap();
            dst_mut.amount = new_amount;
            dst_mut.withheld_fee = new_withheld;
        }

        Ok((net_amount, fee))
    }

    pub fn harvest_withheld_tokens_to_mint(
        &mut self,
        mint_key: Pubkey,
        sources: &[Pubkey],
    ) -> Result<u64, TokenError> {
        if !self.mints.contains_key(&mint_key) {
            return Err(TokenError::MintNotFound(mint_key));
        }
        let mut harvested = 0u64;
        let unique_sources: std::collections::HashSet<_> = sources.iter().copied().collect();
        for key in &unique_sources {
            let acc = self
                .token_accounts
                .get(key)
                .ok_or(TokenError::AccountNotFound(*key))?;
            if acc.mint != mint_key {
                return Err(TokenError::MintMismatch {
                    expected: mint_key,
                    actual: acc.mint,
                });
            }
            harvested = harvested
                .checked_add(acc.withheld_fee)
                .ok_or(TokenError::Overflow)?;
        }
        let new_withheld = self.mints[&mint_key]
            .withheld_amount
            .checked_add(harvested)
            .ok_or(TokenError::Overflow)?;
        for key in unique_sources {
            self.token_accounts.get_mut(&key).unwrap().withheld_fee = 0;
        }
        self.mints.get_mut(&mint_key).unwrap().withheld_amount = new_withheld;
        Ok(harvested)
    }

    pub fn withdraw_withheld_tokens_from_mint(
        &mut self,
        mint_key: Pubkey,
        dest_account: Pubkey,
        authority: Pubkey,
    ) -> Result<u64, TokenError> {
        let mint = self
            .mints
            .get_mut(&mint_key)
            .ok_or(TokenError::MintNotFound(mint_key))?;
        let fee_auth = mint
            .extensions
            .transfer_fee
            .as_ref()
            .and_then(|c| c.withdraw_withheld_authority);
        if fee_auth != Some(authority) {
            return Err(TokenError::UnauthorizedAuthority);
        }
        let amount = mint.withheld_amount;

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
        dest.amount = dest
            .amount
            .checked_add(amount)
            .ok_or(TokenError::Overflow)?;
        mint.withheld_amount = 0;
        Ok(amount)
    }

    pub fn burn(
        &mut self,
        account_key: Pubkey,
        mint_key: Pubkey,
        authority: Pubkey,
        amount: u64,
    ) -> Result<(), TokenError> {
        let mint_perm_delegate = self
            .mints
            .get(&mint_key)
            .ok_or(TokenError::MintNotFound(mint_key))?
            .extensions
            .permanent_delegate;

        let acc = self
            .token_accounts
            .get_mut(&account_key)
            .ok_or(TokenError::AccountNotFound(account_key))?;
        if acc.mint != mint_key {
            return Err(TokenError::MintMismatch {
                expected: mint_key,
                actual: acc.mint,
            });
        }
        if acc.owner != authority && mint_perm_delegate != Some(authority) {
            return Err(TokenError::UnauthorizedAuthority);
        }
        if acc.amount < amount {
            return Err(TokenError::InsufficientFunds {
                needed: amount,
                available: acc.amount,
            });
        }
        acc.amount -= amount;
        self.mints.get_mut(&mint_key).unwrap().supply -= amount;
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
