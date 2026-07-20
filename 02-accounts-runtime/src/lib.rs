//! Account metadata and an educational local runtime.
pub mod account;
pub use account::{Account, AccountMeta, Instruction, RuntimeError, Transaction};
pub mod runtime;
pub mod system_program;
pub use system_program::SystemInstruction;
