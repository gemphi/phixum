//! A fill event representing a completed trade.
//!
//! This module contains FillEvent which is generated when an order
//! is filled by the exchange and contains all relevant execution information.

use super::order_side::OrderSide;
use crate::greeks::GreeksData;
use crate::instruments::InstrumentId;
use serde::{Deserialize, Serialize};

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

/// Parameters for creating a FillEvent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FillParams {
    pub ts_ns: i64,
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub quantity: f64,
    pub price: f64,
    pub fee: f64,
    pub client_order_id: uuid::Uuid,
    pub exchange_order_id: Option<String>,
    pub greeks_snapshot: GreeksData,
}

impl FillEvent {
    /// Create a new FillEvent from FillParams.
    pub fn from_params(p: FillParams) -> Self {
        Self {
            ts_ns: p.ts_ns,
            instrument_id: p.instrument_id,
            side: p.side,
            quantity: p.quantity,
            price: p.price,
            fee: p.fee,
            client_order_id: p.client_order_id,
            exchange_order_id: p.exchange_order_id,
            greeks_snapshot: p.greeks_snapshot,
        }
    }

    /// Create a new simple FillEvent.
    pub fn simple(
        instrument_id: InstrumentId,
        side: OrderSide,
        quantity: f64,
        price: f64,
        client_order_id: uuid::Uuid,
    ) -> Self {
        Self {
            ts_ns: 0,
            instrument_id,
            side,
            quantity,
            price,
            fee: 0.0,
            client_order_id,
            exchange_order_id: None,
            greeks_snapshot: GreeksData::default(),
        }
    }

    /// Calculate the notional value of the fill
    pub fn notional(&self) -> f64 {
        self.quantity * self.price
    }

    /// Calculate the PnL impact (for closing trades)
    pub fn pnl_impact(&self, avg_entry_price: f64) -> f64 {
        let sign = match self.side {
            OrderSide::Buy => 1.0,   // Opening long
            OrderSide::Sell => -1.0, // Opening short or closing long
        };
        sign * self.quantity * (self.price - avg_entry_price) - self.fee
    }
}
