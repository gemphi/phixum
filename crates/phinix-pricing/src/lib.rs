//! phixum-pricing - Black-Scholes engine, IV solver, and vol surface interpolation.
//!
//! This crate implements the core pricing functionality for phixum:
//! - Black-Scholes pricing engine with f32 hot-path and f64 exact implementations
//! - Implied volatility solver with Halley iteration and full convergence fallback
//! - Volatility surface interpolation using bilinear interpolation

pub mod black_scholes;
pub mod implied_volatility;
pub mod vol_surface;

// Re-export key types and functions for convenience
pub use black_scholes::{
    compute_greeks, black_scholes_greeks, black_scholes_greeks_exact,
};
pub use implied_volatility::{imply_vol, imply_vol_and_greeks, refine_vol_and_greeks};
pub use vol_surface::VolSurface;
