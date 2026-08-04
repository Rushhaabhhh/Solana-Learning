//! Borsh layouts for this simulator; on-chain SPL accounts use their native layouts.

use crate::extensions::{InterestBearingConfig, TransferFeeConfig};
use core_primitives::borsh::{BorshDeserialize, BorshError, BorshSerialize};
use core_primitives::Pubkey;

/// Legacy SPL Token Program ID (`TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`).
pub const TOKEN_PROGRAM_ID: Pubkey = Pubkey::new_from_array([
    0x06, 0xdd, 0xf6, 0xe1, 0xd7, 0x65, 0xa1, 0x93, 0xd9, 0xcb, 0xe1, 0x46, 0xce, 0xeb, 0x79, 0xac,
    0x1c, 0xb4, 0x85, 0xed, 0x5f, 0x5b, 0x37, 0x91, 0x3a, 0x8c, 0xf5, 0x85, 0x7e, 0xff, 0x00, 0xa9,
]);

/// SPL Token-2022 Program ID (`TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb`).
pub const TOKEN_2022_PROGRAM_ID: Pubkey = Pubkey::new_from_array([
    0x06, 0xdd, 0xf6, 0xe1, 0xee, 0x75, 0x8f, 0xde, 0x18, 0x42, 0x5d, 0xbc, 0xe4, 0x6c, 0xcd, 0xda,
    0xb6, 0x1a, 0xfc, 0x4d, 0x83, 0xb9, 0x0d, 0x27, 0xfe, 0xbd, 0xf9, 0x28, 0xd8, 0xa1, 0x8b, 0xfc,
]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountState {
    Uninitialized = 0,
    Initialized = 1,
    Frozen = 2,
}

impl BorshSerialize for AccountState {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        out.push(*self as u8);
    }
}

impl BorshDeserialize for AccountState {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize_from(input)? {
            0 => Ok(Self::Uninitialized),
            1 => Ok(Self::Initialized),
            2 => Ok(Self::Frozen),
            other => Err(BorshError::InvalidOptionTag(other)),
        }
    }
}

/// Optional Token-2022 TLV extensions attached to a `Mint`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TokenExtensions {
    pub transfer_fee: Option<TransferFeeConfig>,
    pub non_transferable: bool,
    pub permanent_delegate: Option<Pubkey>,
    pub interest_bearing: Option<InterestBearingConfig>,
}

impl BorshSerialize for TokenExtensions {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        self.transfer_fee.serialize_into(out);
        self.non_transferable.serialize_into(out);
        self.permanent_delegate.serialize_into(out);
        self.interest_bearing.serialize_into(out);
    }
}

impl BorshDeserialize for TokenExtensions {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(Self {
            transfer_fee: Option::<TransferFeeConfig>::deserialize_from(input)?,
            non_transferable: bool::deserialize_from(input)?,
            permanent_delegate: Option::<Pubkey>::deserialize_from(input)?,
            interest_bearing: Option::<InterestBearingConfig>::deserialize_from(input)?,
        })
    }
}

/// SPL Token / Token-2022 Mint account state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mint {
    pub mint_authority: Option<Pubkey>,
    pub supply: u64,
    pub decimals: u8,
    pub is_initialized: bool,
    pub freeze_authority: Option<Pubkey>,
    pub extensions: TokenExtensions,
    pub withheld_amount: u64,
}

impl BorshSerialize for Mint {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        self.mint_authority.serialize_into(out);
        self.supply.serialize_into(out);
        self.decimals.serialize_into(out);
        self.is_initialized.serialize_into(out);
        self.freeze_authority.serialize_into(out);
        self.extensions.serialize_into(out);
        self.withheld_amount.serialize_into(out);
    }
}

impl BorshDeserialize for Mint {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(Self {
            mint_authority: Option::<Pubkey>::deserialize_from(input)?,
            supply: u64::deserialize_from(input)?,
            decimals: u8::deserialize_from(input)?,
            is_initialized: bool::deserialize_from(input)?,
            freeze_authority: Option::<Pubkey>::deserialize_from(input)?,
            extensions: TokenExtensions::deserialize_from(input)?,
            withheld_amount: u64::deserialize_from(input)?,
        })
    }
}

/// SPL Token / Token-2022 Token Account (e.g., ATA) state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenAccount {
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub delegate: Option<Pubkey>,
    pub delegated_amount: u64,
    pub state: AccountState,
    pub close_authority: Option<Pubkey>,
    pub withheld_fee: u64,
}

impl BorshSerialize for TokenAccount {
    fn serialize_into(&self, out: &mut Vec<u8>) {
        self.mint.serialize_into(out);
        self.owner.serialize_into(out);
        self.amount.serialize_into(out);
        self.delegate.serialize_into(out);
        self.delegated_amount.serialize_into(out);
        self.state.serialize_into(out);
        self.close_authority.serialize_into(out);
        self.withheld_fee.serialize_into(out);
    }
}

impl BorshDeserialize for TokenAccount {
    fn deserialize_from(input: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(Self {
            mint: Pubkey::deserialize_from(input)?,
            owner: Pubkey::deserialize_from(input)?,
            amount: u64::deserialize_from(input)?,
            delegate: Option::<Pubkey>::deserialize_from(input)?,
            delegated_amount: u64::deserialize_from(input)?,
            state: AccountState::deserialize_from(input)?,
            close_authority: Option::<Pubkey>::deserialize_from(input)?,
            withheld_fee: u64::deserialize_from(input)?,
        })
    }
}
