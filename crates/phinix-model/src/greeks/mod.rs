//! Greek-related types and traits for options pricing.
//!
//! This module contains the core Greeks types drawn from nautilus-model,
//! with algebraic properties for portfolio aggregation.

pub mod has_greeks;
pub mod option_greeks;
pub mod black_scholes_result;
pub mod greeks_data;
pub mod portfolio_greeks;

// Re-export key types for convenience
pub use has_greeks::HasGreeks;
pub use option_greeks::OptionGreekValues;
pub use black_scholes_result::BlackScholesGreeksResult;
pub use greeks_data::GreeksData;
pub use portfolio_greeks::PortfolioGreeks;
