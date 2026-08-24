//! Data for a specific option strike in the chain.
//!
//! This module contains OptionStrikeData which holds market data
//! and computed Greeks for a specific option contract.

use serde::{Deserialize, Serialize};
use crate::instruments::CryptoOption;

/// Data for a specific option strike in the chain.
///
/// Contains the current market data and computed Greeks for a single
/// option contract at a specific strike price.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionStrikeData {
    /// The option instrument
    pub instrument: CryptoOption,
    
    /// Current bid price
    pub bid: Option<f64>,
    
    /// Current ask price
    pub ask: Option<f64>,
    
    /// Mark price (mid-price or exchange-provided)
    pub mark_price: Option<f64>,
    
    /// Implied volatility
    pub implied_volatility: Option<f64>,
    
    /// Delta from exchange (if available)
    pub delta: Option<f64>,
    
    /// Gamma from exchange (if available)
    pub gamma: Option<f64>,
    
    /// Vega from exchange (if available)
    pub vega: Option<f64>,
    
    /// Theta from exchange (if available)
    pub theta: Option<f64>,
    
    /// Last update timestamp (nanoseconds)
    pub last_update_ns: i64,
}

impl OptionStrikeData {
    /// Create new OptionStrikeData
    pub fn new(instrument: CryptoOption) -> Self {
        Self {
            instrument,
            bid: None,
            ask: None,
            mark_price: None,
            implied_volatility: None,
            delta: None,
            gamma: None,
            vega: None,
            theta: None,
            last_update_ns: 0,
        }
    }
    
    /// Update the market data for this strike
    pub fn update_market_data(
        &mut self,
        bid: Option<f64>,
        ask: Option<f64>,
        mark_price: Option<f64>,
        implied_volatility: Option<f64>,
        timestamp_ns: i64,
    ) {
        self.bid = bid;
        self.ask = ask;
        self.mark_price = mark_price;
        self.implied_volatility = implied_volatility;
        self.last_update_ns = timestamp_ns;
    }
    
    /// Update the exchange-provided Greeks
    pub fn update_exchange_greeks(
        &mut self,
        delta: Option<f64>,
        gamma: Option<f64>,
        vega: Option<f64>,
        theta: Option<f64>,
    ) {
        self.delta = delta;
        self.gamma = gamma;
        self.vega = vega;
        self.theta = theta;
    }
    
    /// Get the mid price from bid/ask
    pub fn mid_price(&self) -> Option<f64> {
        match (self.bid, self.ask) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => self.mark_price,
        }
    }
    
    /// Check if the data is stale based on the given timeout
    pub fn is_stale(&self, current_time_ns: i64, timeout_ns: i64) -> bool {
        current_time_ns.saturating_sub(self.last_update_ns) > timeout_ns
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruments::{InstrumentId, OptionKind};

    fn create_test_option() -> CryptoOption {
        CryptoOption::new(
            InstrumentId::new("BTC-25DEC24-50000-C".to_string()),
            "BTC".to_string(),
            OptionKind::Call,
            50000.0,
            1765680000000000000, // 2024-12-25
            2,
        )
    }

    #[test]
    fn test_option_strike_data_creation() {
        let option = create_test_option();
        let data = OptionStrikeData::new(option);
        
        assert_eq!(data.instrument.strike_price, 50000.0);
        assert_eq!(data.bid, None);
        assert_eq!(data.ask, None);
        assert_eq!(data.last_update_ns, 0);
    }

    #[test]
    fn test_update_market_data() {
        let option = create_test_option();
        let mut data = OptionStrikeData::new(option);
        
        data.update_market_data(
            Some(49000.0),
            Some(51000.0),
            Some(50000.0),
            Some(0.8),
            1734048000000000000,
        );
        
        assert_eq!(data.bid, Some(49000.0));
        assert_eq!(data.ask, Some(51000.0));
        assert_eq!(data.mark_price, Some(50000.0));
        assert_eq!(data.implied_volatility, Some(0.8));
        assert_eq!(data.last_update_ns, 1734048000000000000);
    }

    #[test]
    fn test_update_exchange_greeks() {
        let option = create_test_option();
        let mut data = OptionStrikeData::new(option);
        
        data.update_exchange_greeks(Some(0.5), Some(0.01), Some(0.2), Some(-0.05));
        
        assert_eq!(data.delta, Some(0.5));
        assert_eq!(data.gamma, Some(0.01));
        assert_eq!(data.vega, Some(0.2));
        assert_eq!(data.theta, Some(-0.05));
    }

    #[test]
    fn test_mid_price() {
        let option = create_test_option();
        let mut data = OptionStrikeData::new(option);
        
        // Test with bid and ask
        data.update_market_data(Some(49000.0), Some(51000.0), None, None, 0);
        assert_eq!(data.mid_price(), Some(50000.0));
        
        // Test with only mark price
        data.update_market_data(None, None, Some(50000.0), None, 0);
        assert_eq!(data.mid_price(), Some(50000.0));
        
        // Test with no prices
        data.update_market_data(None, None, None, None, 0);
        assert_eq!(data.mid_price(), None);
    }

    #[test]
    fn test_is_stale() {
        let option = create_test_option();
        let mut data = OptionStrikeData::new(option);
        
        let current_time = 1734048000000000000;
        let timeout = 60000000000; // 1 minute in nanoseconds
        
        // Fresh data
        data.update_market_data(None, None, None, None, current_time);
        assert!(!data.is_stale(current_time, timeout));
        
        // Stale data
        let stale_time = current_time - timeout - 1;
        data.update_market_data(None, None, None, None, stale_time);
        assert!(data.is_stale(current_time, timeout));
    }
}
