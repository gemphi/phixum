//! Event types for the trading system.
//!
//! This module contains event types that flow through the system including
//! FillEvent, MarketDataTick, and related event types.

pub mod fill_event;
pub mod market_data_tick;
pub mod order_side;
pub mod quote_update;

// Re-export key types for convenience
pub use fill_event::{FillEvent, FillParams};
pub use market_data_tick::MarketDataTick;
pub use order_side::OrderSide;
pub use quote_update::QuoteUpdate;
