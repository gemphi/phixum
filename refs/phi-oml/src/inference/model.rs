//! MLModel — a handle to a loaded model that can execute predictions.

use std::collections::HashMap;
use std::path::Path;

use crate::error::PhiMlError;

use super::{MLFeatureValue, MLPrediction, MLPredictionOptions};

/// State of an MLModel instance.
#[derive(Debug, Clone, PartialEq)]
pub enum MLModelState {
    /// The model has not been loaded from disk.
    Unloaded,
    /// The model is loaded and ready for predictions.
    Loaded {
        /// The file path from which the model was loaded.
        path: String,
    },
}

/// Metadata describing a model's input and output feature names.
#[derive(Debug, Clone)]
pub struct ModelMetadata {
    /// Names of the model's expected input features.
    pub input_names: Vec<String>,
    /// Names of the model's output features.
    pub output_names: Vec<String>,
}

/// A handle to a loaded model that can execute predictions.
///
/// Use [`MLModel::load`] to create a loaded model from a file path,
/// or [`MLModel::new`] to create an unloaded placeholder.
#[derive(Debug)]
pub struct MLModel {
    state: MLModelState,
    metadata: Option<ModelMetadata>,
}

impl MLModel {
    /// Create a new unloaded model.
    pub fn new() -> Self {
        Self {
            state: MLModelState::Unloaded,
            metadata: None,
        }
    }

    /// Load a model definition from a file path.
    ///
    /// Returns `PhiMlError::Io` if the file does not exist or cannot be read.
    pub fn load(path: &Path) -> Result<Self, PhiMlError> {
        if !path.exists() {
            return Err(PhiMlError::Io {
                operation: "MLModel::load".to_string(),
                source: std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("Model file not found: {}", path.display()),
                ),
            });
        }

        let metadata = ModelMetadata {
            input_names: vec!["input".to_string()],
            output_names: vec!["output".to_string()],
        };

        Ok(Self {
            state: MLModelState::Loaded {
                path: path.to_string_lossy().to_string(),
            },
            metadata: Some(metadata),
        })
    }

    /// Run a prediction with the given input features.
    ///
    /// # Errors
    ///
    /// - `PhiMlError::Runtime` if the model is not loaded.
    /// - `PhiMlError::Config` if `inputs` is empty.
    pub fn predict(
        &self,
        inputs: &HashMap<String, MLFeatureValue>,
        _options: &MLPredictionOptions,
    ) -> Result<MLPrediction, PhiMlError> {
        // Check model is loaded
        if self.state == MLModelState::Unloaded {
            return Err(PhiMlError::Runtime {
                operation: "MLModel::predict".to_string(),
                cause: "Model is not loaded. Call MLModel::load() first.".to_string(),
            });
        }

        // Check inputs are non-empty
        if inputs.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLModel::predict".to_string(),
                message: "At least one input feature is required.".to_string(),
            });
        }

        // Stub prediction: echo inputs as outputs (platform-agnostic placeholder).
        // A real implementation would delegate to ONNX or another backend.
        let mut outputs = HashMap::new();
        if let Some(ref metadata) = self.metadata {
            for output_name in &metadata.output_names {
                outputs.insert(output_name.clone(), MLFeatureValue::Float(0.0));
            }
        } else {
            outputs.insert("output".to_string(), MLFeatureValue::Float(0.0));
        }

        Ok(MLPrediction { outputs })
    }

    /// Get the current model state.
    pub fn state(&self) -> &MLModelState {
        &self.state
    }

    /// Get the model metadata, if available.
    pub fn metadata(&self) -> Option<&ModelMetadata> {
        self.metadata.as_ref()
    }
}

impl Default for MLModel {
    fn default() -> Self {
        Self::new()
    }
}
