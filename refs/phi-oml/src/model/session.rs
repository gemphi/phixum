//! Inference session for ONNX model execution.
//!
//! Provides [`InferenceSession`] which wraps a parsed [`OnnxModel`] and executes
//! inference with input shape validation.

use crate::error::PhiMlError;

use super::parser::OnnxModel;
use super::tensor::{validate_shape, ModelTensor};

/// Compute preference for inference execution.
///
/// Determines which hardware backends the inference session may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComputePreference {
    /// Use only CPU for inference.
    CpuOnly,
    /// Use CPU and GPU (if available) for inference.
    CpuAndGpu,
    /// Use all available compute resources (default).
    All,
}

impl Default for ComputePreference {
    fn default() -> Self {
        Self::All
    }
}

/// An inference session bound to a parsed ONNX model.
///
/// Validates input tensor shapes against the model's declared inputs before
/// executing inference. The session holds a reference to the model graph and
/// the selected compute preference.
#[derive(Debug, Clone)]
pub struct InferenceSession {
    /// The parsed ONNX model this session is bound to.
    model: OnnxModel,
    /// Compute preference for this session.
    compute_pref: ComputePreference,
}

impl InferenceSession {
    /// Create a new inference session for the given model and compute preference.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::Config`] if the model has no declared inputs.
    pub fn new(model: OnnxModel, compute_pref: ComputePreference) -> Result<Self, PhiMlError> {
        if model.input_shapes.is_empty() {
            return Err(PhiMlError::Config {
                operation: "InferenceSession::new".to_string(),
                message: "model has no declared input shapes".to_string(),
            });
        }

        Ok(Self {
            model,
            compute_pref,
        })
    }

    /// Run inference with the provided input tensors.
    ///
    /// Validates that:
    /// - The number of input tensors matches the model's declared inputs
    /// - Each input tensor's shape matches the corresponding declared input shape
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::Config`] on input count or shape mismatch.
    /// Returns [`PhiMlError::Runtime`] on inference execution failure.
    ///
    /// # Implementation Note
    ///
    /// Currently returns placeholder output tensors matching the model's declared
    /// output shapes. Full inference execution will use the `ort` crate.
    pub fn run(&self, inputs: &[ModelTensor]) -> Result<Vec<ModelTensor>, PhiMlError> {
        // Validate input count
        if inputs.len() != self.model.input_shapes.len() {
            return Err(PhiMlError::Config {
                operation: "InferenceSession::run".to_string(),
                message: format!(
                    "expected {} input tensor(s), provided {}",
                    self.model.input_shapes.len(),
                    inputs.len()
                ),
            });
        }

        // Validate each input shape
        for (i, (input, declared_shape)) in inputs
            .iter()
            .zip(self.model.input_shapes.iter())
            .enumerate()
        {
            validate_shape(declared_shape, &input.shape).map_err(|e| PhiMlError::Config {
                operation: "InferenceSession::run".to_string(),
                message: format!("input tensor {}: {}", i, e),
            })?;
        }

        // Stub: produce placeholder outputs matching declared output shapes.
        // Full inference will use the `ort` crate at runtime.
        let outputs = self
            .model
            .output_shapes
            .iter()
            .map(|shape| {
                let size: usize = shape.iter().product();
                ModelTensor::new(vec![0.0; size], shape.clone())
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(outputs)
    }

    /// Returns the compute preference for this session.
    pub fn compute_preference(&self) -> ComputePreference {
        self.compute_pref
    }

    /// Returns a reference to the underlying model.
    pub fn model(&self) -> &OnnxModel {
        &self.model
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_model() -> OnnxModel {
        OnnxModel {
            path: std::path::PathBuf::from("test.onnx"),
            opset_version: 13,
            input_shapes: vec![vec![1, 3, 224, 224]],
            output_shapes: vec![vec![1, 1000]],
            name: "test_model".to_string(),
        }
    }

    #[test]
    fn test_session_creation() {
        let model = make_test_model();
        let session = InferenceSession::new(model, ComputePreference::All).unwrap();
        assert_eq!(session.compute_preference(), ComputePreference::All);
    }

    #[test]
    fn test_session_creation_no_inputs() {
        let model = OnnxModel {
            path: std::path::PathBuf::from("empty.onnx"),
            opset_version: 13,
            input_shapes: vec![],
            output_shapes: vec![vec![1, 1000]],
            name: "empty".to_string(),
        };
        let result = InferenceSession::new(model, ComputePreference::CpuOnly);
        assert!(result.is_err());
    }

    #[test]
    fn test_session_run_valid_input() {
        let model = make_test_model();
        let session = InferenceSession::new(model, ComputePreference::CpuOnly).unwrap();

        let input = ModelTensor::new(vec![0.0; 1 * 3 * 224 * 224], vec![1, 3, 224, 224]).unwrap();
        let outputs = session.run(&[input]).unwrap();

        assert_eq!(outputs.len(), 1);
        assert_eq!(outputs[0].shape, vec![1, 1000]);
    }

    #[test]
    fn test_session_run_wrong_input_count() {
        let model = make_test_model();
        let session = InferenceSession::new(model, ComputePreference::All).unwrap();

        let input1 =
            ModelTensor::new(vec![0.0; 1 * 3 * 224 * 224], vec![1, 3, 224, 224]).unwrap();
        let input2 =
            ModelTensor::new(vec![0.0; 1 * 3 * 224 * 224], vec![1, 3, 224, 224]).unwrap();

        let result = session.run(&[input1, input2]);
        assert!(result.is_err());
    }

    #[test]
    fn test_session_run_shape_mismatch() {
        let model = make_test_model();
        let session = InferenceSession::new(model, ComputePreference::All).unwrap();

        // Wrong shape: [1, 3, 128, 128] instead of [1, 3, 224, 224]
        let input = ModelTensor::new(vec![0.0; 1 * 3 * 128 * 128], vec![1, 3, 128, 128]).unwrap();
        let result = session.run(&[input]);
        assert!(result.is_err());
    }

    #[test]
    fn test_compute_preference_default() {
        assert_eq!(ComputePreference::default(), ComputePreference::All);
    }
}
