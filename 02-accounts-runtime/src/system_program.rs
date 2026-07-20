//! Native Solana System Program (`11111111111111111111111111111111`).
//!
//! Enforces Solana's core ownership and lamport invariants:
//! - Only the System Program can create new accounts, allocate their initial byte buffer,
//!   assign ownership to another program, or transfer lamports from system-owned wallets.
//! - Assigning ownership requires zeroed account data (preventing spoofing of another
//!   program's initialized account state).

use crate::account::{Account, AccountMeta, Instruction, RuntimeError};
use crate::runtime::ExecutionContext;
use core_primitives::borsh::{BorshDeserialize, BorshSerialize};
use core_primitives::rent::minimum_balance_for_rent_exemption;
use core_primitives::Pubkey;

pub const SYSTEM_BASE_CU: u64 = 150;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SystemInstruction {
    CreateAccount {
        lamports: u64,
        space: u64,
        owner: Pubkey,
    },
    Transfer {
        lamports: u64,
    },
    Assign {
        owner: Pubkey,
    },
    Allocate {
        space: u64,
    },
}

impl SystemInstruction {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::CreateAccount {
                lamports,
                space,
                owner,
            } => {
                0u32.serialize_into(&mut out);
                lamports.serialize_into(&mut out);
                space.serialize_into(&mut out);
                owner.serialize_into(&mut out);
            }
            Self::Assign { owner } => {
                1u32.serialize_into(&mut out);
                owner.serialize_into(&mut out);
            }
            Self::Transfer { lamports } => {
                2u32.serialize_into(&mut out);
                lamports.serialize_into(&mut out);
            }
            Self::Allocate { space } => {
                8u32.serialize_into(&mut out);
                space.serialize_into(&mut out);
            }
        }
        out
    }

    pub fn decode(mut bytes: &[u8]) -> Result<Self, RuntimeError> {
        let tag = u32::deserialize_from(&mut bytes)
            .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?;
        match tag {
            0 => Ok(Self::CreateAccount {
                lamports: u64::deserialize_from(&mut bytes)
                    .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?,
                space: u64::deserialize_from(&mut bytes)
                    .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?,
                owner: Pubkey::deserialize_from(&mut bytes)
                    .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?,
            }),
            1 => Ok(Self::Assign {
                owner: Pubkey::deserialize_from(&mut bytes)
                    .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?,
            }),
            2 => Ok(Self::Transfer {
                lamports: u64::deserialize_from(&mut bytes)
                    .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?,
            }),
            8 => Ok(Self::Allocate {
                space: u64::deserialize_from(&mut bytes)
                    .map_err(|e| RuntimeError::InvalidInstructionData(format!("{e:?}")))?,
            }),
            other => Err(RuntimeError::InvalidInstructionData(format!(
                "Unknown SystemInstruction tag {other}"
            ))),
        }
    }

    pub fn create_account_ix(
        payer: Pubkey,
        new_account: Pubkey,
        lamports: u64,
        space: u64,
        owner: Pubkey,
    ) -> Instruction {
        Instruction::new(
            Pubkey::SYSTEM_PROGRAM_ID,
            vec![
                AccountMeta::new(payer, true),
                AccountMeta::new(new_account, true),
            ],
            Self::CreateAccount {
                lamports,
                space,
                owner,
            }
            .encode(),
        )
    }

    pub fn transfer_ix(from: Pubkey, to: Pubkey, lamports: u64) -> Instruction {
        Instruction::new(
            Pubkey::SYSTEM_PROGRAM_ID,
            vec![AccountMeta::new(from, true), AccountMeta::new(to, false)],
            Self::Transfer { lamports }.encode(),
        )
    }

    pub fn assign_ix(account: Pubkey, owner: Pubkey) -> Instruction {
        Instruction::new(
            Pubkey::SYSTEM_PROGRAM_ID,
            vec![AccountMeta::new(account, true)],
            Self::Assign { owner }.encode(),
        )
    }

    pub fn allocate_ix(account: Pubkey, space: u64) -> Instruction {
        Instruction::new(
            Pubkey::SYSTEM_PROGRAM_ID,
            vec![AccountMeta::new(account, true)],
            Self::Allocate { space }.encode(),
        )
    }
}

pub fn process_system_instruction(
    ctx: &mut ExecutionContext<'_>,
    accounts: &[AccountMeta],
    data: &[u8],
) -> Result<(), RuntimeError> {
    ctx.consume_cu(SYSTEM_BASE_CU)?;
    let ix = SystemInstruction::decode(data)?;

    match ix {
        SystemInstruction::CreateAccount {
            lamports,
            space,
            owner,
        } => {
            if accounts.len() < 2 {
                return Err(RuntimeError::NotEnoughAccountKeys);
            }
            let payer = &accounts[0];
            let new_acc = &accounts[1];

            if !payer.is_signer {
                return Err(RuntimeError::MissingRequiredSignature(payer.pubkey));
            }
            if !new_acc.is_signer {
                return Err(RuntimeError::MissingRequiredSignature(new_acc.pubkey));
            }
            if !payer.is_writable {
                return Err(RuntimeError::AccountNotWritable(payer.pubkey));
            }
            if !new_acc.is_writable {
                return Err(RuntimeError::AccountNotWritable(new_acc.pubkey));
            }

            // Ensure target account is uninitialized (empty data & system-owned if pre-funded)
            if let Some(existing) = ctx.get_account(&new_acc.pubkey) {
                if !existing.data.is_empty() || existing.owner != Pubkey::SYSTEM_PROGRAM_ID {
                    return Err(RuntimeError::AccountAlreadyInitialized(new_acc.pubkey));
                }
            }

            let min_rent = minimum_balance_for_rent_exemption(space as usize);
            let existing_lamports = ctx
                .get_account(&new_acc.pubkey)
                .map(|a| a.lamports)
                .unwrap_or(0);
            let final_lamports = existing_lamports
                .checked_add(lamports)
                .ok_or(RuntimeError::ArithmeticOverflow)?;
            if final_lamports < min_rent {
                return Err(RuntimeError::NotRentExempt {
                    pubkey: new_acc.pubkey,
                    lamports: final_lamports,
                    required: min_rent,
                });
            }

            // Debit payer
            let payer_acc = ctx.get_account_mut(&payer.pubkey)?;
            if payer_acc.owner != Pubkey::SYSTEM_PROGRAM_ID {
                return Err(RuntimeError::IncorrectProgramOwner {
                    pubkey: payer.pubkey,
                    expected: Pubkey::SYSTEM_PROGRAM_ID,
                    actual: payer_acc.owner,
                });
            }
            if payer_acc.lamports < lamports {
                return Err(RuntimeError::InsufficientFunds {
                    pubkey: payer.pubkey,
                    needed: lamports,
                    available: payer_acc.lamports,
                });
            }
            payer_acc.lamports -= lamports;

            // Create / overwrite target account
            let created = Account::new(final_lamports, space as usize, owner);
            ctx.insert_account(new_acc.pubkey, created);
            ctx.log(format!(
                "SystemProgram::CreateAccount {} ({} bytes, owner={})",
                new_acc.pubkey, space, owner
            ));
            Ok(())
        }
        SystemInstruction::Transfer { lamports } => {
            if accounts.len() < 2 {
                return Err(RuntimeError::NotEnoughAccountKeys);
            }
            let from = &accounts[0];
            let to = &accounts[1];

            if !from.is_signer {
                return Err(RuntimeError::MissingRequiredSignature(from.pubkey));
            }
            if !from.is_writable {
                return Err(RuntimeError::AccountNotWritable(from.pubkey));
            }
            if !to.is_writable {
                return Err(RuntimeError::AccountNotWritable(to.pubkey));
            }

            let from_acc = ctx.get_account_mut(&from.pubkey)?;
            if from_acc.owner != Pubkey::SYSTEM_PROGRAM_ID {
                return Err(RuntimeError::IncorrectProgramOwner {
                    pubkey: from.pubkey,
                    expected: Pubkey::SYSTEM_PROGRAM_ID,
                    actual: from_acc.owner,
                });
            }
            if !from_acc.data.is_empty() {
                return Err(RuntimeError::NonEmptyDataOnSystemTransfer(from.pubkey));
            }
            if from_acc.lamports < lamports {
                return Err(RuntimeError::InsufficientFunds {
                    pubkey: from.pubkey,
                    needed: lamports,
                    available: from_acc.lamports,
                });
            }
            from_acc.lamports -= lamports;

            if from.pubkey == to.pubkey {
                let self_acc = ctx.get_account_mut(&from.pubkey)?;
                self_acc.lamports = self_acc
                    .lamports
                    .checked_add(lamports)
                    .ok_or(RuntimeError::ArithmeticOverflow)?;
            } else {
                let to_acc = ctx.get_or_create_system_account(to.pubkey);
                to_acc.lamports = to_acc
                    .lamports
                    .checked_add(lamports)
                    .ok_or(RuntimeError::ArithmeticOverflow)?;
            }
            ctx.log(format!(
                "SystemProgram::Transfer {} lamports {} -> {}",
                lamports, from.pubkey, to.pubkey
            ));
            Ok(())
        }
        SystemInstruction::Assign { owner } => {
            if accounts.is_empty() {
                return Err(RuntimeError::NotEnoughAccountKeys);
            }
            let target = &accounts[0];
            if !target.is_signer {
                return Err(RuntimeError::MissingRequiredSignature(target.pubkey));
            }
            if !target.is_writable {
                return Err(RuntimeError::AccountNotWritable(target.pubkey));
            }
            let acc = ctx.get_account_mut(&target.pubkey)?;
            if acc.owner != Pubkey::SYSTEM_PROGRAM_ID {
                return Err(RuntimeError::IncorrectProgramOwner {
                    pubkey: target.pubkey,
                    expected: Pubkey::SYSTEM_PROGRAM_ID,
                    actual: acc.owner,
                });
            }
            if !acc.data_is_zeroed() {
                return Err(RuntimeError::NonZeroDataOnAssign(target.pubkey));
            }
            acc.owner = owner;
            ctx.log(format!(
                "SystemProgram::Assign {} -> {}",
                target.pubkey, owner
            ));
            Ok(())
        }
        SystemInstruction::Allocate { space } => {
            if accounts.is_empty() {
                return Err(RuntimeError::NotEnoughAccountKeys);
            }
            let target = &accounts[0];
            if !target.is_signer {
                return Err(RuntimeError::MissingRequiredSignature(target.pubkey));
            }
            if !target.is_writable {
                return Err(RuntimeError::AccountNotWritable(target.pubkey));
            }
            let acc = ctx.get_account_mut(&target.pubkey)?;
            if acc.owner != Pubkey::SYSTEM_PROGRAM_ID {
                return Err(RuntimeError::IncorrectProgramOwner {
                    pubkey: target.pubkey,
                    expected: Pubkey::SYSTEM_PROGRAM_ID,
                    actual: acc.owner,
                });
            }
            if !acc.data.is_empty() {
                return Err(RuntimeError::AccountAlreadyInitialized(target.pubkey));
            }
            acc.data = vec![0u8; space as usize];
            ctx.log(format!(
                "SystemProgram::Allocate {} ({} bytes)",
                target.pubkey, space
            ));
            Ok(())
        }
    }
}
