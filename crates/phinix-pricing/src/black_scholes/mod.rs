//! Black-Scholes pricing engine
//!
//! This module implements the Black-Scholes-Merton model for European option pricing.
//! Supports both f32 (fast) and f64 (exact) computation.

pub mod implementations;

pub use implementations::{
    BlackScholesGreeksResult, Greeks, OptionInputs, RiskInputs,
    black_scholes_call, black_scholes_put, compute_greeks,
    black_scholes_greeks, black_scholes_greeks_exact,
};
