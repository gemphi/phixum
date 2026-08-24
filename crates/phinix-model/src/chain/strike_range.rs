//! Configuration for which strikes to quote.
//!
//! This module contains StrikeRange which defines the range of strikes
//! that should be quoted by the trading engine.

use serde::{Deserialize, Serialize};

/// Configuration for which strikes to quote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StrikeRange {
    /// Fixed list of strikes
    Fixed(Vec<f64>),
    
    /// Relative to ATM: N strikes above and below
    AtmRelative {
        /// Number of strikes above ATM
        strikes_above: usize,
        /// Number of strikes below ATM
        strikes_below: usize,
    },
    
    /// Percentage range around ATM
    AtmPercent {
        /// Percentage of underlying price (e.g., 0.2 for 20%)
        pct: f64,
    },
}

impl StrikeRange {
    /// Create a fixed strike range
    pub fn fixed(strikes: Vec<f64>) -> Self {
        Self::Fixed(strikes)
    }
    
    /// Create an ATM-relative strike range
    pub fn atm_relative(strikes_above: usize, strikes_below: usize) -> Self {
        Self::AtmRelative {
            strikes_above,
            strikes_below,
        }
    }
    
    /// Create an ATM percentage strike range
    pub fn atm_percent(pct: f64) -> Self {
        Self::AtmPercent { pct }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strike_range_fixed() {
        let strikes = vec![45000.0, 50000.0, 55000.0];
        let range = StrikeRange::fixed(strikes.clone());
        
        if let StrikeRange::Fixed(result_strikes) = range {
            assert_eq!(result_strikes, strikes);
        } else {
            panic!("Expected Fixed range");
        }
    }

    #[test]
    fn test_strike_range_atm_relative() {
        let range = StrikeRange::atm_relative(2, 2);
        
        if let StrikeRange::AtmRelative { strikes_above, strikes_below } = range {
            assert_eq!(strikes_above, 2);
            assert_eq!(strikes_below, 2);
        } else {
            panic!("Expected AtmRelative range");
        }
    }

    #[test]
    fn test_strike_range_atm_percent() {
        let range = StrikeRange::atm_percent(0.2);
        
        if let StrikeRange::AtmPercent { pct } = range {
            assert_eq!(pct, 0.2);
        } else {
            panic!("Expected AtmPercent range");
        }
    }

    #[test]
    fn test_strike_range_equality() {
        let fixed1 = StrikeRange::fixed(vec![100.0, 200.0]);
        let fixed2 = StrikeRange::fixed(vec![100.0, 200.0]);
        let fixed3 = StrikeRange::fixed(vec![100.0, 300.0]);
        
        assert_eq!(fixed1, fixed2);
        assert_ne!(fixed1, fixed3);
        
        let relative1 = StrikeRange::atm_relative(2, 2);
        let relative2 = StrikeRange::atm_relative(2, 2);
        let relative3 = StrikeRange::atm_relative(3, 2);
        
        assert_eq!(relative1, relative2);
        assert_ne!(relative1, relative3);
        
        let percent1 = StrikeRange::atm_percent(0.2);
        let percent2 = StrikeRange::atm_percent(0.2);
        let percent3 = StrikeRange::atm_percent(0.3);
        
        assert_eq!(percent1, percent2);
        assert_ne!(percent1, percent3);
    }

    #[test]
    fn test_strike_range_clone() {
        let original = StrikeRange::fixed(vec![100.0, 200.0]);
        let cloned = original.clone();
        
        assert_eq!(original, cloned);
    }
}
