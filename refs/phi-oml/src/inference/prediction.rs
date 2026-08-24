//! MLPrediction and MLPredictionOptions — structured output and configuration for inference.

use std::collections::HashMap;

use super::MLFeatureValue;

/// Structured output from model inference.
///
/// Contains a mapping of output feature names to their computed values.
#[derive(Debug, Clone, PartialEq)]
pub struct MLPrediction {
    /// Named output features produced by the model.
    pub outputs: HashMap<String, MLFeatureValue>,
}

/// Configuration for prediction execution.
///
/// Controls batch size and compute device preferences.
#[derive(Debug, Clone)]
pub struct MLPredictionOptions {
    /// Number of samples to process in a single batch.
    pub batch_size: usize,
    /// If true, restrict execution to CPU only (no GPU acceleration).
    pub cpu_only: bool,
}

impl Default for MLPredictionOptions {
    fn default() -> Self {
        Self {
            batch_size: 1,
            cpu_only: false,
        }
    }
}
