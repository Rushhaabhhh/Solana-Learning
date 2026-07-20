//! Core Solana account, instruction, transaction, and runtime error types.

use core_primitives::rent::minimum_balance_for_rent_exemption;
use core_primitives::Pubkey;
use std::fmt;

pub const DEFAULT_COMPUTE_UNIT_LIMIT: u64 = 200_000;
pub const MAX_COMPUTE_UNIT_LIMIT: u64 = 1_400_000;

/// Fundamental Solana ledger state unit: every wallet, program, PDA, and token account
/// is an `Account` indexed by its 32-byte `Pubkey`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub lamports: u64,
    pub data: Vec<u8>,
    pub owner: Pubkey,
    pub executable: bool,
    pub rent_epoch: u64,
}

impl Account {
    pub fn new(lamports: u64, space: usize, owner: Pubkey) -> Self {
        Self {
            lamports,
            data: vec![0u8; space],
            owner,
            executable: false,
            rent_epoch: 0,
        }
    }

    pub fn new_executable(lamports: u64, owner: Pubkey) -> Self {
        Self {
            lamports,
            data: Vec::new(),
            owner,
            executable: true,
            rent_epoch: 0,
        }
    }

    /// True if the account holds at least 2 years of rent (or 0 lamports for closed accounts).
    pub fn is_rent_exempt(&self) -> bool {
        self.lamports == 0 || self.lamports >= minimum_balance_for_rent_exemption(self.data.len())
    }

    pub fn data_is_zeroed(&self) -> bool {
        self.data.iter().all(|&b| b == 0)
    }
}

/// Declares how an instruction intends to access an account.
/// Sealevel reads these upfront to schedule non-overlapping transactions in parallel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountMeta {
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

impl AccountMeta {
    pub const fn new(pubkey: Pubkey, is_signer: bool) -> Self {
        Self {
            pubkey,
            is_signer,
            is_writable: true,
        }
    }

    pub const fn new_readonly(pubkey: Pubkey, is_signer: bool) -> Self {
        Self {
            pubkey,
            is_signer,
            is_writable: false,
        }
    }
}

/// Single invocation of an on-chain program inside a transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub program_id: Pubkey,
    pub accounts: Vec<AccountMeta>,
    pub data: Vec<u8>,
}

impl Instruction {
    pub fn new(program_id: Pubkey, accounts: Vec<AccountMeta>, data: Vec<u8>) -> Self {
        Self {
            program_id,
            accounts,
            data,
        }
    }
}

/// Atomic bundle of one or more instructions with verified transaction-level signers
/// and an explicit Compute Unit (CU) budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub instructions: Vec<Instruction>,
    pub signers: Vec<Pubkey>,
    pub compute_unit_limit: u64,
}

impl Transaction {
    pub fn new(instructions: Vec<Instruction>, signers: Vec<Pubkey>) -> Self {
        Self {
            instructions,
            signers,
            compute_unit_limit: DEFAULT_COMPUTE_UNIT_LIMIT,
        }
    }

    pub fn with_compute_limit(mut self, limit: u64) -> Self {
        self.compute_unit_limit = limit.min(MAX_COMPUTE_UNIT_LIMIT);
        self
    }
}

/// Errors produced by the runtime or invoked programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeError {
    AccountNotFound(Pubkey),
    MissingRequiredSignature(Pubkey),
    AccountNotWritable(Pubkey),
    IncorrectProgramOwner {
        pubkey: Pubkey,
        expected: Pubkey,
        actual: Pubkey,
    },
    InsufficientFunds {
        pubkey: Pubkey,
        needed: u64,
        available: u64,
    },
    AccountAlreadyInitialized(Pubkey),
    NonZeroDataOnAssign(Pubkey),
    NonEmptyDataOnSystemTransfer(Pubkey),
    NotRentExempt {
        pubkey: Pubkey,
        lamports: u64,
        required: u64,
    },
    ReadonlyAccountModified(Pubkey),
    LamportBalanceMismatch {
        before: u128,
        after: u128,
    },
    ComputeBudgetExceeded {
        used: u64,
        limit: u64,
    },
    ProgramNotFound(Pubkey),
    InvalidInstructionData(String),
    NotEnoughAccountKeys,
    ArithmeticOverflow,
    Custom(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for RuntimeError {}
