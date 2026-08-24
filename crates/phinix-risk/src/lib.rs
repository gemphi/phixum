//! phixum-risk - Risk gateway, position limits, and CollateralResource.
//!
//! This crate implements risk management for the phixum trading system,
//! including position limits, margin requirements, and the Move-VM pattern
//! for collateral resource management.

pub mod collateral;
pub mod limits;
pub mod gateway;

pub use collateral::{CollateralError, CollateralPool, CollateralResource};
pub use gateway::RiskGateway;
pub use limits::{PositionTracker, RiskLimits, RiskRejection};
