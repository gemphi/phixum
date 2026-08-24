//! Aggregated portfolio Greeks.
//!
//! This module contains PortfolioGreeks which represents the net Greeks
/// across all open positions with PnL tracking.

use serde::{Deserialize, Serialize};
use std::ops::Add;
use super::{
    has_greeks::HasGreeks,
    option_greeks::OptionGreekValues,
};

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
    use crate::greeks::option_greeks::OptionGreekValues;

    #[test]
    fn test_portfolio_greeks_creation() {
        let greeks = OptionGreekValues::new(0.5, 0.01, 0.2, -0.05, 0.1);
        let portfolio = PortfolioGreeks::new(greeks, 1000.0, 1234567890000000000);
        
        assert_eq!(portfolio.pnl, 1000.0);
        assert_eq!(portfolio.ts_event, 1234567890000000000);
        assert_eq!(portfolio.delta(), 0.5);
        assert_eq!(portfolio.gamma(), 0.01);
    }

    #[test]
    fn test_portfolio_greeks_zero() {
        let zero = PortfolioGreeks::zero(1234567890000000000);
        
        assert_eq!(zero.pnl, 0.0);
        assert_eq!(zero.ts_event, 1234567890000000000);
        assert_eq!(zero.delta(), 0.0);
        assert_eq!(zero.gamma(), 0.0);
        assert_eq!(zero.vega(), 0.0);
        assert_eq!(zero.theta(), 0.0);
        assert_eq!(zero.rho(), 0.0);
    }

    #[test]
    fn test_portfolio_greeks_addition() {
        let greeks1 = OptionGreekValues::new(0.5, 0.01, 0.2, -0.05, 0.1);
        let greeks2 = OptionGreekValues::new(-0.3, 0.005, 0.15, -0.03, 0.08);
        
        let portfolio1 = PortfolioGreeks::new(greeks1, 1000.0, 1000000000000000000);
        let portfolio2 = PortfolioGreeks::new(greeks2, 500.0, 2000000000000000000);
        
        let combined = portfolio1 + portfolio2;
        
        assert_eq!(combined.pnl, 1500.0);
        assert_eq!(combined.ts_event, 2000000000000000000); // max timestamp
        assert_eq!(combined.delta(), 0.2); // 0.5 + (-0.3)
        assert_eq!(combined.gamma(), 0.015); // 0.01 + 0.005
        assert_eq!(combined.vega(), 0.35); // 0.2 + 0.15
        assert_eq!(combined.theta(), -0.08); // -0.05 + (-0.03)
        assert_eq!(combined.rho(), 0.18); // 0.1 + 0.08
    }

    #[test]
    fn test_portfolio_greeks_default() {
        let default = PortfolioGreeks::default();
        
        assert_eq!(default.pnl, 0.0);
        assert_eq!(default.ts_event, 0);
        assert_eq!(default.delta(), 0.0);
        assert_eq!(default.gamma(), 0.0);
    }
}
