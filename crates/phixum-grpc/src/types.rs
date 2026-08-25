use serde::{Deserialize, Serialize};

/// Request for current portfolio Greeks.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PortfolioGreeksRequest {}

/// Request for option chain snapshot by underlying and expiry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionChainRequest {
    /// Underlying symbol.
    pub underlying: String,
    /// Expiry key encoded as ISO date.
    pub expiry: String,
}
