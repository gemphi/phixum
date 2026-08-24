use crate::features::FeatureRow;

/// Spread optimizer facade.
#[derive(Debug, Default, Clone)]
pub struct SpreadOptimiser;

impl SpreadOptimiser {
    /// Creates a spread optimizer.
    pub fn new() -> Self {
        Self
    }

    /// Predicts a conservative half-spread from features.
    pub fn predict_half_spread(&self, row: &FeatureRow) -> f64 {
        (row.realised_vol_1h.max(row.dvol_at_fill / 100.0) * 0.01).max(0.001)
    }
}
