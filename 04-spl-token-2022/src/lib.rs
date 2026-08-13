//! Educational SPL-style token state and checked ledger operations.
pub mod extensions;
pub mod state;
pub use state::*;
pub mod ata;
pub use ata::{derive_associated_token_address, ASSOCIATED_TOKEN_PROGRAM_ID};
pub mod processor;
pub use extensions::InterestBearingConfig;
pub use extensions::TransferFeeConfig;
pub use processor::{TokenError, TokenLedger};
