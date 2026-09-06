//! In-memory DeFi protocol exercises with checked arithmetic.
pub mod math;
pub use math::*;
pub mod escrow;
pub use escrow::{EscrowEngine, EscrowOffer};
pub mod amm;
pub use amm::{AmmPool, MINIMUM_LIQUIDITY};
pub mod staking;
pub use staking::StakingPool;
pub mod lending;
pub use lending::{LendingPool, UserPosition};
pub mod oracle;
pub use oracle::{OracleGuardrails, PriceFeed};
