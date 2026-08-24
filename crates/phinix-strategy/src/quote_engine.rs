use phixum_model::{InstrumentId, StrikeRange};
use serde::{Deserialize, Serialize};

/// Quote generation configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteConfig {
    /// Strike selection rule.
    pub strike_range: StrikeRange,
    /// Default quote size.
    pub default_size: f64,
    /// Quote staleness timeout in milliseconds.
    pub stale_quote_timeout_ms: u64,
}

/// Two-sided quote for an instrument.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    /// Instrument identifier.
    pub instrument_id: InstrumentId,
    /// Bid price.
    pub bid: f64,
    /// Ask price.
    pub ask: f64,
    /// Bid quantity.
    pub bid_size: f64,
    /// Ask quantity.
    pub ask_size: f64,
}

/// Automated options quote engine.
#[derive(Debug, Clone)]
pub struct QuoteEngine {
    /// Static quote configuration.
    pub config: QuoteConfig,
}

impl QuoteEngine {
    /// Creates a quote engine.
    pub fn new(config: QuoteConfig) -> Self {
        Self { config }
    }

    /// Builds a quote from a mid price and absolute half-spread.
    pub fn quote_from_mid(&self, instrument_id: InstrumentId, mid: f64, half_spread: f64) -> Quote {
        Quote {
            instrument_id,
            bid: (mid - half_spread).max(0.0),
            ask: mid + half_spread,
            bid_size: self.config.default_size,
            ask_size: self.config.default_size,
        }
    }
}
