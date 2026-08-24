//! Unified Inference Pipeline — platform-agnostic model inference types.
//!
//! This module provides the core types for running model predictions:
//! - [`MLFeatureValue`] — tagged union of typed input/output values
//! - [`MLModel`] — handle to a loaded model with prediction capabilities
//! - [`MLPrediction`] — structured prediction output
//! - [`MLPredictionOptions`] — configuration for prediction execution

pub mod feature_value;
pub mod model;
pub mod prediction;

pub use feature_value::MLFeatureValue;
pub use model::{MLModel, MLModelState, ModelMetadata};
pub use prediction::{MLPrediction, MLPredictionOptions};
