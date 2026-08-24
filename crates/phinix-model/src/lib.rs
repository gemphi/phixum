//! phixum-model - core domain types shared across all phixum crates.
//!
//! This crate has no internal phixum dependencies; it is the shared vocabulary
//! of the system.

#[path = "greeks/mod.rs"]
pub mod greeks;
#[path = "instruments/mod.rs"]
pub mod instruments;
#[path = "chain/mod.rs"]
pub mod chain;
#[path = "events/mod.rs"]
pub mod events;
#[path = "orders/mod.rs"]
pub mod orders;

// Re-export key types for convenience
pub use greeks::{
    OptionGreekValues, BlackScholesGreeksResult, GreeksData, PortfolioGreeks, HasGreeks,
};
pub use instruments::{CryptoOption, OptionKind, InstrumentId};
pub use chain::{OptionChainSlice, OptionStrikeData, StrikeRange};
pub use events::{FillEvent, MarketDataTick, OrderSide, QuoteUpdate};
pub use orders::{OrderRequest, OrderType, OrderStatus, OrderAmendment, OrderCancellation};
