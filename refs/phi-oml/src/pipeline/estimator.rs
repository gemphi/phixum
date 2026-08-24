//! Composable trainable pipeline component protocol.
//!
//! The `EstimatorProtocol` trait defines a composable pipeline component that
//! trains on data and produces a fitted [`TransformerProtocol`](super::TransformerProtocol)
//! implementation. This follows the fit/transform pattern where an estimator learns
//! parameters from training data and produces a transformer that can apply the
//! learned transformation to new data.
//!
//! # Examples
//!
//! ```ignore
//! use phi_oml::pipeline::{EstimatorProtocol, TransformerProtocol};
//! use phi_oml::error::PhiMlError;
//! use std::collections::HashMap;
//!
//! struct MeanNormalizer {
//!     mean: f64,
//! }
//!
//! impl TransformerProtocol for MeanNormalizer {
//!     type Input = f64;
//!     type Output = f64;
//!
//!     fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
//!         Ok(input - self.mean)
//!     }
//! }
//!
//! struct MeanNormalizerEstimator;
//!
//! impl EstimatorProtocol for MeanNormalizerEstimator {
//!     type Input = f64;
//!     type Fitted = MeanNormalizer;
//!
//!     fn fit(&self, training_data: &[Self::Input]) -> Result<Self::Fitted, PhiMlError> {
//!         let mean = training_data.iter().sum::<f64>() / training_data.len() as f64;
//!         Ok(MeanNormalizer { mean })
//!     }
//!
//!     fn validation_metrics(&self) -> Option<HashMap<String, f64>> {
//!         None
//!     }
//! }
//! ```

use std::collections::HashMap;

use crate::error::PhiMlError;
use super::TransformerProtocol;

/// A composable pipeline component that trains on data and produces a fitted
/// [`TransformerProtocol`] implementation.
///
/// Estimators encapsulate the learning process: they accept training data via
/// [`fit`](EstimatorProtocol::fit) and produce a trained transformer that can
/// apply the learned transformation to new data.
///
/// # Associated Types
///
/// - `Input` — the type of individual training samples
/// - `Fitted` — the trained transformer type produced by [`fit`](EstimatorProtocol::fit),
///   which must implement [`TransformerProtocol`]
///
/// # Validation Metrics
///
/// After fitting, [`validation_metrics`](EstimatorProtocol::validation_metrics) may
/// return a map of metric names to values (e.g., accuracy, loss) computed on a
/// held-out validation split during training.
pub trait EstimatorProtocol {
    /// The type of individual training samples.
    type Input;

    /// The trained transformer type produced by fitting.
    ///
    /// This type must implement [`TransformerProtocol`], allowing it to be
    /// used in a pipeline after training.
    type Fitted: TransformerProtocol;

    /// Train on the provided data and produce a fitted transformer.
    ///
    /// # Arguments
    ///
    /// * `training_data` — a slice of training samples used to learn parameters
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError` if training fails (e.g., insufficient data,
    /// invalid configuration, or convergence failure).
    fn fit(&self, training_data: &[Self::Input]) -> Result<Self::Fitted, PhiMlError>;

    /// Return validation metrics computed during the most recent fit, if available.
    ///
    /// Returns `None` if no validation was performed (e.g., no validation split
    /// was configured, or `fit` has not been called yet).
    ///
    /// Common metric keys include `"accuracy"`, `"loss"`, `"rmse"`, `"mae"`.
    fn validation_metrics(&self) -> Option<HashMap<String, f64>>;
}
