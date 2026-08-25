//! Greek-related types and traits for options pricing.
//!
//! This module contains the core Greeks types drawn from nautilus-model,
//! with algebraic properties for portfolio aggregation.

pub mod black_scholes_result;
pub mod greeks_data;
pub mod has_greeks;
pub mod option_greeks;
pub mod portfolio_greeks;
pub mod tensor_greeks;

// Re-export key types for convenience
pub use black_scholes_result::BlackScholesGreeksResult;
pub use greeks_data::{GreeksData, GreeksDataParams};
pub use has_greeks::HasGreeks;
pub use option_greeks::OptionGreekValues;
pub use portfolio_greeks::PortfolioGreeks;
pub use tensor_greeks::TensorGreeks;
