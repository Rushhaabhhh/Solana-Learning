//! SDK-compatible PDA derivation and a local CPI simulator.
pub mod pda;
pub use pda::*;
pub mod cpi;
pub use cpi::{CpiContext, CpiError, CpiRuntime, MAX_CPI_DEPTH};
pub mod close;
pub use close::{close_account_safely, CLOSED_ACCOUNT_DISCRIMINATOR};
