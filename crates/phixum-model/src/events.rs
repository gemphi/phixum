//! Event types for the trading system.
//!
//! This module contains event types that flow through the system including
//! FillEvent, MarketDataTick, and related event types.

use crate::greeks::GreeksData;
use crate::instruments::InstrumentId;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Side of a trade or order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderSide {
    /// Buy side
    Buy,
    /// Sell side
    Sell,
}

impl OrderSide {
    /// Check if this is a buy order
    pub fn is_buy(&self) -> bool {
        matches!(self, OrderSide::Buy)
    }
    
    /// Check if this is a sell order
    pub fn is_sell(&self) -> bool {
        matches!(self, OrderSide::Sell)
    }
    
    /// Get the sign for position calculations (+1 for buy, -1 for sell)
    pub fn sign(&self) -> f64 {
        match self {
            OrderSide::Buy => 1.0,
            OrderSide::Sell => -1.0,
        }
    }
    
    /// Get the opposite side
    pub fn opposite(&self) -> Self {
        match self {
            OrderSide::Buy => OrderSide::Sell,
            OrderSide::Sell => OrderSide::Buy,
        }
    }
}

impl fmt::Display for OrderSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderSide::Buy => write!(f, "BUY"),
            OrderSide::Sell => write!(f, "SELL"),
        }
    }
}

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

/// Types of market data ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MarketDataTick {
    /// Ticker data for an instrument
    Ticker {
        /// Instrument identifier
        instrument_id: InstrumentId,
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
            MarketDataTick::InstrumentList { .. } => chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0),
            MarketDataTick::SpotPrice { ts_ns, .. } => *ts_ns,
        }
    }
    
    /// Check if this tick is for the given instrument
    pub fn is_for_instrument(&self, instrument_id: &InstrumentId) -> bool {
        match self {
            MarketDataTick::Ticker { instrument_id: tick_id, .. } => tick_id == instrument_id,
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
    
    /// Create a ticker tick
    pub fn ticker(
        instrument_id: InstrumentId,
        bid: Option<f64>,
        ask: Option<f64>,
        mark_price: Option<f64>,
        implied_volatility: Option<f64>,
        ts_ns: i64,
    ) -> Self {
        Self::Ticker {
            instrument_id,
            bid,
            ask,
            mark_price,
            implied_volatility,
            ts_ns,
        }
    }
    
    /// Create a DVOL update tick
    pub fn dvol_update(index_name: String, volatility: f64, ts_ns: i64) -> Self {
        Self::DvolvUpdate {
            index_name,
            volatility,
            ts_ns,
        }
    }
    
    /// Create an instrument list tick
    pub fn instrument_list(instruments: Vec<crate::instruments::CryptoOption>) -> Self {
        Self::InstrumentList { instruments }
    }
    
    /// Create a spot price tick
    pub fn spot_price(underlying: String, price: f64, ts_ns: i64) -> Self {
        Self::SpotPrice {
            underlying,
            price,
            ts_ns,
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::fill_event::FillParams;
    use crate::greeks::{GreeksData, GreeksDataParams, OptionGreekValues};
    use crate::instruments::{CryptoOption, OptionKind};

    #[test]
    fn test_order_side() {
        let buy = OrderSide::Buy;
        let sell = OrderSide::Sell;
        
        assert!(buy.is_buy());
        assert!(!buy.is_sell());
        assert!(!sell.is_buy());
        assert!(sell.is_sell());
        
        assert_eq!(buy.sign(), 1.0);
        assert_eq!(sell.sign(), -1.0);
        
        assert_eq!(buy.opposite(), OrderSide::Sell);
        assert_eq!(sell.opposite(), OrderSide::Buy);
        
        assert_eq!(buy.to_string(), "BUY");
        assert_eq!(sell.to_string(), "SELL");
    }

    #[test]
    fn test_fill_event() {
        let instrument_id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let client_order_id = uuid::Uuid::new_v4();
        
        let greeks = GreeksData::from_params(GreeksDataParams {
            instrument_id: "BTC-25DEC24-50000-C".to_string(),
            is_call: true,
            strike: 50000.0,
            expiry_in_years: 0.1,
            quantity: 1.0,
            underlying_price: 50000.0,
            vol: 0.8,
            greeks: OptionGreekValues::new(0.5, 0.01, 0.2, -0.05, 0.1),
            itm_prob: 0.6,
        });
        
        let fill = FillEvent::from_params(FillParams {
            ts_ns: 1734048000000000000,
            instrument_id,
            side: OrderSide::Buy,
            quantity: 1.0,
            price: 50000.0,
            fee: 5.0,
            client_order_id,
            exchange_order_id: Some("exchange_123".to_string()),
            greeks_snapshot: greeks,
        });
        
        assert_eq!(fill.notional(), 50000.0);
        assert_eq!(fill.pnl_impact(49000.0), 995.0); // (50000-49000)*1 - 5
    }

    #[test]
    fn test_market_data_tick() {
        let instrument_id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let ts = 1734048000000000000;
        
        let ticker = MarketDataTick::ticker(
            instrument_id.clone(),
            Some(49000.0),
            Some(51000.0),
            Some(50000.0),
            Some(0.8),
            ts,
        );
        
        assert!(ticker.is_for_instrument(&instrument_id));
        assert_eq!(ticker.timestamp_ns(), ts);
        assert!(!ticker.is_dvol());
        assert_eq!(ticker.get_dvol(), None);
        
        let dvol = MarketDataTick::dvol_update("BTC_USD".to_string(), 0.85, ts);
        assert!(!dvol.is_for_instrument(&instrument_id));
        assert!(dvol.is_dvol());
        assert_eq!(dvol.get_dvol(), Some(0.85));
        
        let spot = MarketDataTick::spot_price("BTC".to_string(), 50000.0, ts);
        assert!(!spot.is_for_instrument(&instrument_id));
        assert!(!spot.is_dvol());
    }

    #[test]
    fn test_quote_update() {
        let instrument_id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let ts = 1734048000000000000;
        
        let quote = QuoteUpdate::new(
            instrument_id.clone(),
            Some(49000.0),
            Some(51000.0),
            Some(1.0),
            Some(1.0),
            ts,
            true,
        );
        
        assert_eq!(quote.mid_price(), Some(50000.0));
        assert_eq!(quote.spread(), Some(2000.0));
        assert!(quote.active);
        
        let inactive = QuoteUpdate::inactive(instrument_id, ts);
        assert_eq!(inactive.mid_price(), None);
        assert_eq!(inactive.spread(), None);
        assert!(!inactive.active);
    }
}
