//! phixum-strategy - QuoteEngine, OptionChainManager, VolSurfaceManager,
//! DeltaHedger, CircuitBreaker, and Block_STM_Greeks parallel computation.

pub mod block_stm_greeks;
pub mod circuit_breaker;
pub mod delta_hedger;
pub mod option_chain_manager;
pub mod quote_engine;
pub mod strategy_params;
pub mod vol_surface_manager;

pub use block_stm_greeks::compute_portfolio_greeks_parallel;
pub use circuit_breaker::{CircuitBreaker, CircuitBreakerConfig};
pub use delta_hedger::{DeltaHedger, HedgeDecision};
pub use option_chain_manager::OptionChainManager;
pub use quote_engine::{Quote, QuoteConfig, QuoteEngine};
pub use strategy_params::StrategyParams;
pub use vol_surface_manager::VolSurfaceManager;

#[cfg(test)]
mod tests;
