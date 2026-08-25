use serde::{Deserialize, Serialize};

/// Strategy parameters produced by ML or regime rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyParams {
    /// Volatility half-spread.
    pub half_spread_vv: f64,
    /// Delta skew factor.
    pub delta_skew_factor: f64,
    /// Maximum delta skew threshold.
    pub max_delta_skew: f64,
}

impl Default for StrategyParams {
    fn default() -> Self {
        Self {
            half_spread_vv: 0.005,
            delta_skew_factor: 0.001,
            max_delta_skew: 0.1,
        }
    }
}
