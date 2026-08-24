//! Quote update event for streaming to clients.
//!
//! This module contains QuoteUpdate which represents quote updates
//! that are streamed to gRPC clients.

use serde::{Deserialize, Serialize};
use crate::instruments::InstrumentId;

/// Quote update event for streaming to clients.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuoteUpdate {
    /// Instrument identifier
    pub instrument_id: InstrumentId,
    
    /// Bid price
    pub bid_price: Option<f64>,
    
    /// Ask price
    pub ask_price: Option<f64>,
    
    /// Bid size
    pub bid_size: Option<f64>,
    
    /// Ask size
    pub ask_size: Option<f64>,
    
    /// Timestamp (nanoseconds)
    pub ts_ns: i64,
    
    /// Quote status (active/inactive)
    pub active: bool,
}

impl QuoteUpdate {
    /// Create a new quote update
    pub fn new(
        instrument_id: InstrumentId,
        bid_price: Option<f64>,
        ask_price: Option<f64>,
        bid_size: Option<f64>,
        ask_size: Option<f64>,
        ts_ns: i64,
        active: bool,
    ) -> Self {
        Self {
            instrument_id,
            bid_price,
            ask_price,
            bid_size,
            ask_size,
            ts_ns,
            active,
        }
    }
    
    /// Create an inactive quote (cancellation)
    pub fn inactive(instrument_id: InstrumentId, ts_ns: i64) -> Self {
        Self {
            instrument_id,
            bid_price: None,
            ask_price: None,
            bid_size: None,
            ask_size: None,
            ts_ns,
            active: false,
        }
    }
    
    /// Get the mid price if both bid and ask are present
    pub fn mid_price(&self) -> Option<f64> {
        match (self.bid_price, self.ask_price) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => None,
        }
    }
    
    /// Get the spread if both bid and ask are present
    pub fn spread(&self) -> Option<f64> {
        match (self.bid_price, self.ask_price) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }
}
