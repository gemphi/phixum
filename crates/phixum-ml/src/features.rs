use serde::{Deserialize, Serialize};

/// Per-fill feature row for spread optimization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureRow {
    /// Strike divided by spot.
    pub strike_moneyness: f64,
    /// Time to expiry in years.
    pub time_to_expiry: f64,
    /// Realized volatility over the prior hour.
    pub realised_vol_1h: f64,
    /// DVOL at fill time.
    pub dvol_at_fill: f64,
    /// Net delta at fill time.
    pub net_delta_at_fill: f64,
    /// Spread at fill time.
    pub spread_at_fill: f64,
}

/// Stateless feature extractor facade.
#[derive(Debug, Default, Clone)]
pub struct FeatureExtractor;

impl FeatureExtractor {
    /// Creates a feature extractor.
    pub fn new() -> Self {
        Self
    }
}
