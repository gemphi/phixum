use serde::{Deserialize, Serialize};

/// Runtime strategy parameters consumed by quote generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyParams {
    /// Volatility half-spread used around mid IV.
    pub half_spread_vv: f64,
    /// Delta skew factor applied when inventory breaches threshold.
    pub delta_skew_factor: f64,
    /// Maximum tolerated net delta before quote skewing or hedging.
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
