//! Types of market data ticks.
//!
//! This module contains MarketDataTick which represents different
//! types of market data events flowing through the system.

use serde::{Deserialize, Serialize};

/// Types of market data ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MarketDataTick {
    /// Ticker data for an instrument
    Ticker {
        /// Instrument identifier
        instrument_id: crate::instruments::InstrumentId,
        /// Best bid price
        bid: Option<f64>,
        /// Best ask price
        ask: Option<f64>,
        /// Mark price (mid-price or exchange-provided)
        mark_price: Option<f64>,
        /// Implied volatility (for options)
        implied_volatility: Option<f64>,
        /// Timestamp (nanoseconds)
        ts_ns: i64,
    },

    /// DVOL (Deribit Volatility Index) update
    DvolvUpdate {
        /// Index name (e.g., "BTC_USD", "ETH_USD")
        index_name: String,
        /// Volatility value
        volatility: f64,
        /// Timestamp (nanoseconds)
        ts_ns: i64,
    },

    /// Instrument list update
    InstrumentList {
        /// List of available instruments
        instruments: Vec<crate::instruments::CryptoOption>,
    },

    /// Spot price update
    SpotPrice {
        /// Underlying symbol
        underlying: String,
        /// Spot price
        price: f64,
        /// Timestamp (nanoseconds)
        ts_ns: i64,
    },
}

impl MarketDataTick {
    /// Get the timestamp of the tick
    pub fn timestamp_ns(&self) -> i64 {
        match self {
            MarketDataTick::Ticker { ts_ns, .. } => *ts_ns,
            MarketDataTick::DvolvUpdate { ts_ns, .. } => *ts_ns,
            MarketDataTick::InstrumentList { .. } => {
                chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
            }
            MarketDataTick::SpotPrice { ts_ns, .. } => *ts_ns,
        }
    }

    /// Check if this tick is for the given instrument
    pub fn is_for_instrument(&self, instrument_id: &crate::instruments::InstrumentId) -> bool {
        match self {
            MarketDataTick::Ticker {
                instrument_id: tick_id,
                ..
            } => tick_id == instrument_id,
            _ => false,
        }
    }

    /// Check if this is a DVOL update
    pub fn is_dvol(&self) -> bool {
        matches!(self, MarketDataTick::DvolvUpdate { .. })
    }

    /// Get the DVOL value if this is a DVOL update
    pub fn get_dvol(&self) -> Option<f64> {
        match self {
            MarketDataTick::DvolvUpdate { volatility, .. } => Some(*volatility),
            _ => None,
        }
    }
}
