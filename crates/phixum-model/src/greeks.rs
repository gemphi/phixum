//! Greek-related types and traits for options pricing.
//!
//! This module contains the core Greeks types drawn from nautilus-model,
//! with algebraic properties for portfolio aggregation.

use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul};

/// Trait for types that expose Greek values.
///
/// This provides uniform access to Greeks across different types
/// (single option results, per-instrument data, portfolio aggregates).
pub trait HasGreeks {
    /// Get the delta of the position/instrument
    fn delta(&self) -> f64;
    
    /// Get the gamma of the position/instrument
    fn gamma(&self) -> f64;
    
    /// Get the vega of the position/instrument
    fn vega(&self) -> f64;
    
    /// Get the theta of the position/instrument
    fn theta(&self) -> f64;
    
    /// Get the rho of the position/instrument
    fn rho(&self) -> f64;
}

/// Core Greek values for an option position.
///
/// This struct represents the fundamental Greeks (delta, gamma, vega, theta, rho)
/// for a single option or position. It implements algebraic operations
/// to support portfolio aggregation without heap allocation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OptionGreekValues {
    /// Delta - rate of change of option price with respect to underlying price
    pub delta: f64,
    
    /// Gamma - rate of change of delta with respect to underlying price
    pub gamma: f64,
    
    /// Vega - rate of change of option price with respect to volatility
    pub vega: f64,
    
    /// Theta - rate of change of option price with respect to time
    pub theta: f64,
    
    /// Rho - rate of change of option price with respect to interest rate
    pub rho: f64,
}

impl OptionGreekValues {
    /// Create a new OptionGreekValues with all zeros
    pub fn zero() -> Self {
        Self {
            delta: 0.0,
            gamma: 0.0,
            vega: 0.0,
            theta: 0.0,
            rho: 0.0,
        }
    }
    
    /// Create a new OptionGreekValues with the given values
    pub fn new(delta: f64, gamma: f64, vega: f64, theta: f64, rho: f64) -> Self {
        Self {
            delta,
            gamma,
            vega,
            theta,
            rho,
        }
    }
}

impl Default for OptionGreekValues {
    fn default() -> Self {
        Self::zero()
    }
}

impl Add for OptionGreekValues {
    type Output = Self;
    
    fn add(self, other: Self) -> Self {
        Self {
            delta: self.delta + other.delta,
            gamma: self.gamma + other.gamma,
            vega: self.vega + other.vega,
            theta: self.theta + other.theta,
            rho: self.rho + other.rho,
        }
    }
}

impl Mul<f64> for OptionGreekValues {
    type Output = Self;
    
    fn mul(self, scalar: f64) -> Self {
        Self {
            delta: self.delta * scalar,
            gamma: self.gamma * scalar,
            vega: self.vega * scalar,
            theta: self.theta * scalar,
            rho: self.rho * scalar,
        }
    }
}

impl HasGreeks for OptionGreekValues {
    fn delta(&self) -> f64 {
        self.delta
    }
    
    fn gamma(&self) -> f64 {
        self.gamma
    }
    
    fn vega(&self) -> f64 {
        self.vega
    }
    
    fn theta(&self) -> f64 {
        self.theta
    }
    
    fn rho(&self) -> f64 {
        self.rho
    }
}

/// Result of a Black-Scholes computation.
///
/// Contains the option price and all Greeks for a single option.
/// This is the output type for the pricing engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlackScholesGreeksResult {
    /// Option price
    pub price: f64,
    
    /// Implied volatility used in the computation
    pub vol: f64,
    
    /// Delta
    pub delta: f64,
    
    /// Gamma
    pub gamma: f64,
    
    /// Vega
    pub vega: f64,
    
    /// Theta (per calendar day)
    pub theta: f64,
    
    /// In-the-money probability
    pub itm_prob: f64,
}

impl BlackScholesGreeksResult {
    /// Create a new BlackScholesGreeksResult
    pub fn new(
        price: f64,
        vol: f64,
        delta: f64,
        gamma: f64,
        vega: f64,
        theta: f64,
        itm_prob: f64,
    ) -> Self {
        Self {
            price,
            vol,
            delta,
            gamma,
            vega,
            theta,
            itm_prob,
        }
    }
}

impl HasGreeks for BlackScholesGreeksResult {
    fn delta(&self) -> f64 {
        self.delta
    }
    
    fn gamma(&self) -> f64 {
        self.gamma
    }
    
    fn vega(&self) -> f64 {
        self.vega
    }
    
    fn theta(&self) -> f64 {
        self.theta
    }
    
    fn rho(&self) -> f64 {
        // rho is not included in BlackScholesGreeksResult
        0.0
    }
}

/// Per-instrument Greeks with full context.
///
/// Contains Greeks data for a specific instrument along with
/// the market context (strike, expiry, underlying price, volatility, etc.).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GreeksData {
    /// Instrument identifier
    pub instrument_id: String,
    
    /// Whether this is a call option (true) or put option (false)
    pub is_call: bool,
    
    /// Strike price
    pub strike: f64,
    
    /// Time to expiry in years
    pub expiry_in_years: f64,
    
    /// Position quantity (positive for long, negative for short)
    pub quantity: f64,
    
    /// Underlying price at computation time
    pub underlying_price: f64,
    
    /// Implied volatility at computation time
    pub vol: f64,
    
    /// Greek values
    pub greeks: OptionGreekValues,
    
    /// In-the-money probability
    pub itm_prob: f64,
}

impl GreeksData {
    /// Create new GreeksData
    pub fn new(
        instrument_id: String,
        is_call: bool,
        strike: f64,
        expiry_in_years: f64,
        quantity: f64,
        underlying_price: f64,
        vol: f64,
        greeks: OptionGreekValues,
        itm_prob: f64,
    ) -> Self {
        Self {
            instrument_id,
            is_call,
            strike,
            expiry_in_years,
            quantity,
            underlying_price,
            vol,
            greeks,
            itm_prob,
        }
    }
}

impl HasGreeks for GreeksData {
    fn delta(&self) -> f64 {
        self.greeks.delta
    }
    
    fn gamma(&self) -> f64 {
        self.greeks.gamma
    }
    
    fn vega(&self) -> f64 {
        self.greeks.vega
    }
    
    fn theta(&self) -> f64 {
        self.greeks.theta
    }
    
    fn rho(&self) -> f64 {
        self.greeks.rho
    }
}

/// Aggregated portfolio Greeks.
///
/// Represents the net Greeks across all open positions.
/// Includes PnL tracking and timestamp for the computation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PortfolioGreeks {
    /// Aggregated Greek values
    pub greeks: OptionGreekValues,
    
    /// Realized PnL
    pub pnl: f64,
    
    /// Timestamp of the computation (nanoseconds since epoch)
    pub ts_event: i64,
}

impl PortfolioGreeks {
    /// Create new PortfolioGreeks
    pub fn new(greeks: OptionGreekValues, pnl: f64, ts_event: i64) -> Self {
        Self {
            greeks,
            pnl,
            ts_event,
        }
    }
    
    /// Create PortfolioGreeks with zero values
    pub fn zero(ts_event: i64) -> Self {
        Self {
            greeks: OptionGreekValues::zero(),
            pnl: 0.0,
            ts_event,
        }
    }
}

impl Default for PortfolioGreeks {
    fn default() -> Self {
        Self {
            greeks: OptionGreekValues::zero(),
            pnl: 0.0,
            ts_event: 0,
        }
    }
}

impl Add for PortfolioGreeks {
    type Output = Self;
    
    fn add(self, other: Self) -> Self {
        Self {
            greeks: self.greeks + other.greeks,
            pnl: self.pnl + other.pnl,
            ts_event: self.ts_event.max(other.ts_event),
        }
    }
}

impl HasGreeks for PortfolioGreeks {
    fn delta(&self) -> f64 {
        self.greeks.delta
    }
    
    fn gamma(&self) -> f64 {
        self.greeks.gamma
    }
    
    fn vega(&self) -> f64 {
        self.greeks.vega
    }
    
    fn theta(&self) -> f64 {
        self.greeks.theta
    }
    
    fn rho(&self) -> f64 {
        self.greeks.rho
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_option_greek_values_commutativity(
            a in prop::num::f64::ANY,
            b in prop::num::f64::ANY,
            c in prop::num::f64::ANY,
            d in prop::num::f64::ANY,
            e in prop::num::f64::ANY
        ) {
            let g1 = OptionGreekValues::new(a, b, c, d, e);
            let g2 = OptionGreekValues::new(b, c, d, e, a);
            
            // Test commutativity of addition
            assert_eq!(g1 + g2, g2 + g1);
        }

        #[test]
        fn test_option_greek_values_distributivity(
            greek_delta in prop::num::f64::ANY,
            greek_gamma in prop::num::f64::ANY,
            greek_vega in prop::num::f64::ANY,
            greek_theta in prop::num::f64::ANY,
            greek_rho in prop::num::f64::ANY,
            scalar in prop::num::f64::NORMAL
        ) {
            let g = OptionGreekValues::new(greek_delta, greek_gamma, greek_vega, greek_theta, greek_rho);
            let zero = OptionGreekValues::zero();
            
            // Test distributivity: (a + b) * c = a * c + b * c
            let left = (g + zero) * scalar;
            let right = g * scalar + zero * scalar;
            
            assert!((left.delta - right.delta).abs() < 1e-10);
            assert!((left.gamma - right.gamma).abs() < 1e-10);
            assert!((left.vega - right.vega).abs() < 1e-10);
            assert!((left.theta - right.theta).abs() < 1e-10);
            assert!((left.rho - right.rho).abs() < 1e-10);
        }

        #[test]
        fn test_additive_identity(
            delta in prop::num::f64::ANY,
            gamma in prop::num::f64::ANY,
            vega in prop::num::f64::ANY,
            theta in prop::num::f64::ANY,
            rho in prop::num::f64::ANY
        ) {
            let g = OptionGreekValues::new(delta, gamma, vega, theta, rho);
            let zero = OptionGreekValues::zero();
            
            // Test additive identity: a + 0 = a
            assert_eq!(g + zero, g);
            assert_eq!(zero + g, g);
        }
    }
}
