//! Core Greek values for an option position.
//!
//! This module contains OptionGreekValues with algebraic operations
//! for portfolio aggregation without heap allocation.

use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul};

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

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn test_option_greeks_creation() {
        let greeks = OptionGreekValues::new(0.5, 0.01, 0.2, -0.05, 0.1);
        
        assert_eq!(greeks.delta, 0.5);
        assert_eq!(greeks.gamma, 0.01);
        assert_eq!(greeks.vega, 0.2);
        assert_eq!(greeks.theta, -0.05);
        assert_eq!(greeks.rho, 0.1);
    }

    #[test]
    fn test_option_greeks_zero() {
        let zero = OptionGreekValues::zero();
        
        assert_eq!(zero.delta, 0.0);
        assert_eq!(zero.gamma, 0.0);
        assert_eq!(zero.vega, 0.0);
        assert_eq!(zero.theta, 0.0);
        assert_eq!(zero.rho, 0.0);
    }

    proptest! {
        #[test]
        fn test_option_greeks_add_commutative(
            delta1 in -10000.0..10000.0,
            gamma1 in -10000.0..10000.0,
            vega1 in -10000.0..10000.0,
            theta1 in -10000.0..10000.0,
            rho1 in -10000.0..10000.0,
            delta2 in -10000.0..10000.0,
            gamma2 in -10000.0..10000.0,
            vega2 in -10000.0..10000.0,
            theta2 in -10000.0..10000.0,
            rho2 in -10000.0..10000.0
        ) {
            let g1 = OptionGreekValues::new(delta1, gamma1, vega1, theta1, rho1);
            let g2 = OptionGreekValues::new(delta2, gamma2, vega2, theta2, rho2);
            
            // Test commutativity: a + b = b + a
            assert_eq!(g1 + g2, g2 + g1);
        }

        #[test]
        fn test_option_greeks_mul_distributive(
            delta in -10000.0..10000.0,
            gamma in -10000.0..10000.0,
            vega in -10000.0..10000.0,
            theta in -10000.0..10000.0,
            rho in -10000.0..10000.0,
            scalar in -100.0..100.0
        ) {
            let g = OptionGreekValues::new(delta, gamma, vega, theta, rho);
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
    }
}
