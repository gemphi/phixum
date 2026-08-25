//! phixum-model - core domain types shared across all phixum crates.
//!
//! This crate has no internal phixum dependencies; it is the shared vocabulary
//! of the system.

#[path = "chain/mod.rs"]
pub mod chain;
#[path = "events/mod.rs"]
pub mod events;
#[path = "greeks/mod.rs"]
pub mod greeks;
#[path = "instruments/mod.rs"]
pub mod instruments;
#[path = "orders/mod.rs"]
pub mod orders;

// Re-export key types for convenience
pub use chain::{OptionChainSlice, OptionStrikeData, StrikeRange};
pub use events::{FillEvent, MarketDataTick, OrderSide, QuoteUpdate};
pub use greeks::{
    BlackScholesGreeksResult, GreeksData, HasGreeks, OptionGreekValues, PortfolioGreeks,
    TensorGreeks,
};
pub use instruments::{CryptoOption, InstrumentId, OptionKind};
pub use orders::{OrderAmendment, OrderCancellation, OrderRequest, OrderStatus, OrderType};
