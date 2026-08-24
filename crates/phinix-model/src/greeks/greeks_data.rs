//! Per-instrument Greeks with full context.
//!
//! This module contains GreeksData which includes market context
//! along with the computed Greeks values.

use serde::{Deserialize, Serialize};
use super::{
    has_greeks::HasGreeks,
    option_greeks::OptionGreekValues,
};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::greeks::option_greeks::OptionGreekValues;

    #[test]
    fn test_greeks_data_creation() {
        let greeks = OptionGreekValues::new(0.5, 0.01, 0.2, -0.05, 0.1);
        let data = GreeksData::new(
            "BTC-25DEC24-50000-C".to_string(),
            true,
            50000.0,
            0.25,
            1.0,
            50000.0,
            0.2,
            greeks,
            0.6,
        );
        
        assert_eq!(data.instrument_id, "BTC-25DEC24-50000-C");
        assert!(data.is_call);
        assert_eq!(data.strike, 50000.0);
        assert_eq!(data.expiry_in_years, 0.25);
        assert_eq!(data.quantity, 1.0);
        assert_eq!(data.underlying_price, 50000.0);
        assert_eq!(data.vol, 0.2);
        assert_eq!(data.itm_prob, 0.6);
    }

    #[test]
    fn test_greeks_data_has_greeks() {
        let greeks = OptionGreekValues::new(0.5, 0.01, 0.2, -0.05, 0.1);
        let data = GreeksData::new(
            "BTC-25DEC24-50000-C".to_string(),
            true,
            50000.0,
            0.25,
            1.0,
            50000.0,
            0.2,
            greeks,
            0.6,
        );
        
        assert_eq!(data.delta(), 0.5);
        assert_eq!(data.gamma(), 0.01);
        assert_eq!(data.vega(), 0.2);
        assert_eq!(data.theta(), -0.05);
        assert_eq!(data.rho(), 0.1);
    }
}
