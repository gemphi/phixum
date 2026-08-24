//! A point-in-time snapshot of an option series for a specific expiry.
//!
//! This module contains OptionChainSlice which maintains all strikes
/// for calls and puts for a given expiration date.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ordered_float::OrderedFloat;
use super::option_strike_data::OptionStrikeData;
use crate::instruments::{CryptoOption, OptionKind};

/// A point-in-time snapshot of an option series for a specific expiry.
///
/// Contains all strikes for calls and puts for a given expiration date,
/// keyed by strike price. This is drawn from nautilus-model's OptionChainSlice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionChainSlice {
    /// Expiration date
    pub expiry: chrono::NaiveDate,
    
    /// At-the-money strike (if available)
    pub atm_strike: Option<f64>,
    
    /// Call options keyed by strike price
    pub calls: BTreeMap<OrderedFloat<f64>, OptionStrikeData>,
    
    /// Put options keyed by strike price
    pub puts: BTreeMap<OrderedFloat<f64>, OptionStrikeData>,
}

impl OptionChainSlice {
    /// Create a new OptionChainSlice for the given expiry
    pub fn new(expiry: chrono::NaiveDate) -> Self {
        Self {
            expiry,
            atm_strike: None,
            calls: BTreeMap::new(),
            puts: BTreeMap::new(),
        }
    }
    
    /// Update or insert a call option at the given strike
    pub fn update_call(&mut self, strike: f64, data: OptionStrikeData) {
        self.calls.insert(OrderedFloat(strike), data);
    }
    
    /// Update or insert a put option at the given strike
    pub fn update_put(&mut self, strike: f64, data: OptionStrikeData) {
        self.puts.insert(OrderedFloat(strike), data);
    }
    
    /// Update a strike (call or put) based on the option kind
    pub fn update_strike(&mut self, instrument: &CryptoOption, data: OptionStrikeData) {
        match instrument.option_kind {
            OptionKind::Call => self.update_call(instrument.strike_price, data),
            OptionKind::Put => self.update_put(instrument.strike_price, data),
        }
    }
    
    /// Get a call option at the given strike
    pub fn get_call(&self, strike: f64) -> Option<&OptionStrikeData> {
        self.calls.get(&OrderedFloat(strike))
    }
    
    /// Get a put option at the given strike
    pub fn get_put(&self, strike: f64) -> Option<&OptionStrikeData> {
        self.puts.get(&OrderedFloat(strike))
    }
    
    /// Get all strikes that have both call and put data
    pub fn get_complete_strikes(&self) -> Vec<f64> {
        let mut strikes = Vec::new();
        for (strike, _) in &self.calls {
            if self.puts.contains_key(strike) {
                strikes.push(strike.0);
            }
        }
        strikes
    }
    
    /// Get the nearest strike to the given price
    pub fn get_nearest_strike(&self, target_price: f64) -> Option<f64> {
        let mut nearest = None;
        let mut min_diff = f64::INFINITY;
        
        // Check calls
        for (strike, _) in &self.calls {
            let diff = (strike.0 - target_price).abs();
            if diff <= min_diff {
                min_diff = diff;
                nearest = Some(strike.0);
            }
        }
        
        // Check puts (might have strikes not in calls)
        for (strike, _) in &self.puts {
            let diff = (strike.0 - target_price).abs();
            if diff <= min_diff {
                min_diff = diff;
                nearest = Some(strike.0);
            }
        }
        
        nearest
    }
    
    /// Update the ATM strike based on the given underlying price
    pub fn update_atm_strike(&mut self, underlying_price: f64) {
        self.atm_strike = self.get_nearest_strike(underlying_price);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruments::{InstrumentId, OptionKind};
    use chrono::NaiveDate;

    fn create_test_option(strike: f64, kind: OptionKind) -> CryptoOption {
        CryptoOption::new(
            InstrumentId::new(format!("BTC-25DEC24-{}-{}", strike, if kind.is_call() { "C" } else { "P" })),
            "BTC".to_string(),
            kind,
            strike,
            1765680000000000000, // 2024-12-25
            2,
        )
    }

    #[test]
    fn test_option_chain_slice_creation() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let chain = OptionChainSlice::new(expiry);
        
        assert_eq!(chain.expiry, expiry);
        assert_eq!(chain.atm_strike, None);
        assert!(chain.calls.is_empty());
        assert!(chain.puts.is_empty());
    }

    #[test]
    fn test_update_strike() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let mut chain = OptionChainSlice::new(expiry);
        
        let call_option = create_test_option(50000.0, OptionKind::Call);
        let call_data = OptionStrikeData::new(call_option.clone());
        
        chain.update_strike(&call_option, call_data);
        
        assert_eq!(chain.calls.len(), 1);
        assert!(chain.get_call(50000.0).is_some());
        assert!(chain.get_put(50000.0).is_none());
    }

    #[test]
    fn test_get_complete_strikes() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let mut chain = OptionChainSlice::new(expiry);
        
        let call_option = create_test_option(50000.0, OptionKind::Call);
        let put_option = create_test_option(50000.0, OptionKind::Put);
        
        let call_data = OptionStrikeData::new(call_option);
        let put_data = OptionStrikeData::new(put_option);
        
        chain.update_strike(&call_data.instrument, call_data.clone());
        chain.update_strike(&put_data.instrument, put_data.clone());
        
        let complete_strikes = chain.get_complete_strikes();
        assert_eq!(complete_strikes, vec![50000.0]);
    }

    #[test]
    fn test_get_nearest_strike() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let mut chain = OptionChainSlice::new(expiry);
        
        // Add some strikes
        for strike in [45000.0, 47000.0, 50000.0, 53000.0] {
            let option = create_test_option(strike, OptionKind::Call);
            let data = OptionStrikeData::new(option);
            let instrument_id = data.instrument.clone();
            chain.update_strike(&instrument_id, data);
        }
        
        let nearest = chain.get_nearest_strike(49000.0);
        assert_eq!(nearest, Some(50000.0));
        
        let nearest = chain.get_nearest_strike(46000.0);
        assert_eq!(nearest, Some(47000.0));
    }

    #[test]
    fn test_update_atm_strike() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let mut chain = OptionChainSlice::new(expiry);
        
        // Add some strikes
        for strike in [45000.0, 47000.0, 50000.0, 53000.0] {
            let option = create_test_option(strike, OptionKind::Call);
            let data = OptionStrikeData::new(option);
            let instrument_id = data.instrument.clone();
            chain.update_strike(&instrument_id, data);
        }
        
        chain.update_atm_strike(49000.0);
        assert_eq!(chain.atm_strike, Some(50000.0));
        
        chain.update_atm_strike(46000.0);
        assert_eq!(chain.atm_strike, Some(47000.0));
    }
}
