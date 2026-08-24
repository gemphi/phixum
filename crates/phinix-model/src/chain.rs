//! Option chain and strike range types.
//!
//! This module contains types for managing option chains including
//! OptionChainSlice, OptionStrikeData, and StrikeRange.

use crate::instruments::{CryptoOption, OptionKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ordered_float::OrderedFloat;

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
            if diff < min_diff {
                min_diff = diff;
                nearest = Some(strike.0);
            }
        }
        
        // Check puts (might have strikes not in calls)
        for (strike, _) in &self.puts {
            let diff = (strike.0 - target_price).abs();
            if diff < min_diff {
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
    
    /// Get the strike range for the given range configuration
    pub fn get_strikes_in_range(&self, range: &StrikeRange, underlying_price: f64) -> Vec<f64> {
        match range {
            StrikeRange::Fixed(strikes) => strikes.clone(),
            StrikeRange::AtmRelative { strikes_above, strikes_below } => {
                if let Some(atm) = self.atm_strike.or_else(|| self.get_nearest_strike(underlying_price)) {
                    let mut strikes = Vec::new();
                    let mut call_strikes: Vec<_> = self.calls.keys().map(|s| s.0).collect();
                    let mut put_strikes: Vec<_> = self.puts.keys().map(|s| s.0).collect();
                    call_strikes.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    put_strikes.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    
                    // Find ATM position in sorted strikes
                    let mut all_strikes = call_strikes;
                    all_strikes.extend(put_strikes);
                    all_strikes.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    all_strikes.dedup();
                    
                    if let Some(atm_idx) = all_strikes.iter().position(|&s| (s - atm).abs() < 0.01) {
                        let start = atm_idx.saturating_sub(*strikes_below);
                        let end = (atm_idx + *strikes_above + 1).min(all_strikes.len());
                        strikes.extend_from_slice(&all_strikes[start..end]);
                    }
                    strikes
                } else {
                    Vec::new()
                }
            }
            StrikeRange::AtmPercent { pct } => {
                let min_strike = underlying_price * (1.0 - pct);
                let max_strike = underlying_price * (1.0 + pct);
                let mut strikes = Vec::new();
                
                for (strike, _) in &self.calls {
                    if strike.0 >= min_strike && strike.0 <= max_strike {
                        strikes.push(strike.0);
                    }
                }
                for (strike, _) in &self.puts {
                    if strike.0 >= min_strike && strike.0 <= max_strike {
                        if !strikes.contains(&strike.0) {
                            strikes.push(strike.0);
                        }
                    }
                }
                strikes.sort_by(|a, b| a.partial_cmp(b).unwrap());
                strikes
            }
        }
    }
}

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
    fn test_option_strike_data() {
        let option = create_test_option(50000.0, OptionKind::Call);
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
        assert_eq!(data.mid_price(), Some(50000.0));
        assert_eq!(data.implied_volatility, Some(0.8));
    }

    #[test]
    fn test_option_chain_slice() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let mut chain = OptionChainSlice::new(expiry);
        
        let call_option = create_test_option(50000.0, OptionKind::Call);
        let put_option = create_test_option(50000.0, OptionKind::Put);
        
        let call_data = OptionStrikeData::new(call_option);
        let put_data = OptionStrikeData::new(put_option);
        
        chain.update_strike(&call_data.instrument, call_data.clone());
        chain.update_strike(&put_data.instrument, put_data.clone());
        
        assert_eq!(chain.get_call(50000.0).unwrap().instrument.strike_price, 50000.0);
        assert_eq!(chain.get_put(50000.0).unwrap().instrument.strike_price, 50000.0);
        
        let complete_strikes = chain.get_complete_strikes();
        assert_eq!(complete_strikes, vec![50000.0]);
    }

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
    fn test_get_strikes_in_range_atm_percent() {
        let expiry = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
        let mut chain = OptionChainSlice::new(expiry);
        
        // Add some strikes
        for strike in [45000.0, 47000.0, 50000.0, 53000.0, 55000.0] {
            let call_option = create_test_option(strike, OptionKind::Call);
            let call_data = OptionStrikeData::new(call_option);
            chain.update_strike(&call_data.instrument, call_data);
        }
        
        let range = StrikeRange::atm_percent(0.1); // 10% around 50000
        let strikes = chain.get_strikes_in_range(&range, 50000.0);
        
        // Should include strikes within 45000-55000 range
        assert!(strikes.contains(&45000.0));
        assert!(strikes.contains(&47000.0));
        assert!(strikes.contains(&50000.0));
        assert!(strikes.contains(&53000.0));
        assert!(strikes.contains(&55000.0));
    }
}
