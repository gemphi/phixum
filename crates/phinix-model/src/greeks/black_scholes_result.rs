//! Result of a Black-Scholes computation.
//!
//! This module contains BlackScholesGreeksResult which is the output
//! type for the pricing engine.

use serde::{Deserialize, Serialize};
use super::has_greeks::HasGreeks;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_black_scholes_result_creation() {
        let result = BlackScholesGreeksResult::new(
            1000.0,
            0.2,
            0.5,
            0.01,
            0.2,
            -0.05,
            0.6,
        );
        
        assert_eq!(result.price, 1000.0);
        assert_eq!(result.vol, 0.2);
        assert_eq!(result.delta, 0.5);
        assert_eq!(result.gamma, 0.01);
        assert_eq!(result.vega, 0.2);
        assert_eq!(result.theta, -0.05);
        assert_eq!(result.itm_prob, 0.6);
    }

    #[test]
    fn test_black_scholes_result_has_greeks() {
        let result = BlackScholesGreeksResult::new(
            1000.0,
            0.2,
            0.5,
            0.01,
            0.2,
            -0.05,
            0.6,
        );
        
        assert_eq!(result.delta(), 0.5);
        assert_eq!(result.gamma(), 0.01);
        assert_eq!(result.vega(), 0.2);
        assert_eq!(result.theta(), -0.05);
        assert_eq!(result.rho(), 0.0); // rho returns 0.0 as not included
    }
}
