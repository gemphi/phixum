//! A fill event representing a completed trade.
//!
//! This module contains FillEvent which is generated when an order
//! is filled by the exchange and contains all relevant execution information.

use serde::{Deserialize, Serialize};
use super::order_side::OrderSide;
use crate::greeks::GreeksData;
use crate::instruments::InstrumentId;

/// A fill event representing a completed trade.
///
/// This event is generated when an order is filled by the exchange
/// and contains all relevant information about the execution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FillEvent {
    /// Timestamp of the fill (nanoseconds since epoch)
    pub ts_ns: i64,
    
    /// Instrument identifier
    pub instrument_id: InstrumentId,
    
    /// Side of the fill
    pub side: OrderSide,
    
    /// Quantity filled
    pub quantity: f64,
    
    /// Fill price
    pub price: f64,
    
    /// Trading fee paid
    pub fee: f64,
    
    /// Client-assigned order ID
    pub client_order_id: uuid::Uuid,
    
    /// Exchange-assigned order ID
    pub exchange_order_id: Option<String>,
    
    /// Greeks snapshot at the time of fill
    pub greeks_snapshot: GreeksData,
}

impl FillEvent {
    /// Create a new FillEvent
    pub fn new(
        ts_ns: i64,
        instrument_id: InstrumentId,
        side: OrderSide,
        quantity: f64,
        price: f64,
        fee: f64,
        client_order_id: uuid::Uuid,
        exchange_order_id: Option<String>,
        greeks_snapshot: GreeksData,
    ) -> Self {
        Self {
            ts_ns,
            instrument_id,
            side,
            quantity,
            price,
            fee,
            client_order_id,
            exchange_order_id,
            greeks_snapshot,
        }
    }
    
    /// Calculate the notional value of the fill
    pub fn notional(&self) -> f64 {
        self.quantity * self.price
    }
    
    /// Calculate the PnL impact (for closing trades)
    pub fn pnl_impact(&self, avg_entry_price: f64) -> f64 {
        let sign = match self.side {
            OrderSide::Buy => 1.0,  // Opening long
            OrderSide::Sell => -1.0, // Opening short or closing long
        };
        sign * self.quantity * (self.price - avg_entry_price) - self.fee
    }
}
