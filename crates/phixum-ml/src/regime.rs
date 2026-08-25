use serde::{Deserialize, Serialize};

/// Market volatility regime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketRegime {
    /// DVOL below low threshold.
    LowVol,
    /// DVOL between low and medium thresholds.
    MedVol,
    /// DVOL above medium threshold.
    HighVol,
}

/// Configurable DVOL thresholds.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RegimeThresholds {
    /// Maximum DVOL for low volatility.
    pub low_vol_max: f64,
    /// Maximum DVOL for medium volatility.
    pub med_vol_max: f64,
}

/// Classifies market regime from DVOL.
#[derive(Debug, Clone, Copy)]
pub struct RegimeClassifier {
    thresholds: RegimeThresholds,
}

impl RegimeClassifier {
    /// Creates a classifier.
    pub fn new(thresholds: RegimeThresholds) -> Self {
        Self { thresholds }
    }

    /// Classifies a DVOL value.
    pub fn classify(&self, dvol: f64) -> MarketRegime {
        if dvol < self.thresholds.low_vol_max {
            MarketRegime::LowVol
        } else if dvol < self.thresholds.med_vol_max {
            MarketRegime::MedVol
        } else {
            MarketRegime::HighVol
        }
    }
}
