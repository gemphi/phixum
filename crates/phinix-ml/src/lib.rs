//! phixum-ml — SpreadOptimiser, RegimeClassifier, ModelRegistry, StrategyParams,
//! and ShadowMode for continuous strategy improvement.

pub mod features;
pub mod params;
pub mod regime;
pub mod registry;
pub mod shadow;
pub mod spread;

pub use features::{FeatureExtractor, FeatureRow};
pub use params::StrategyParams;
pub use regime::{MarketRegime, RegimeClassifier, RegimeThresholds};
pub use registry::{ModelArtifact, ModelRegistry};
pub use shadow::{ShadowMode, ShadowObservation};
pub use spread::SpreadOptimiser;

#[cfg(test)]
mod tests;
