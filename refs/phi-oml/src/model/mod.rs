//! ONNX model loading and inference.
//!
//! This module provides the public API for loading ONNX models and running
//! inference. It is gated behind the `onnx` feature flag.
//!
//! # Usage
//!
//! ```ignore
//! use phi_ml::model::{parse_onnx, InferenceSession, ComputePreference, ModelTensor};
//!
//! let model = parse_onnx(Path::new("model.onnx"))?;
//! let session = InferenceSession::new(model, ComputePreference::All)?;
//! let input = ModelTensor::new(vec![0.0; 150528], vec![1, 3, 224, 224])?;
//! let outputs = session.run(&[input])?;
//! ```

pub mod parser;
pub mod session;
pub mod tensor;

// Re-export primary types for convenient access.
pub use parser::{parse_onnx, OnnxModel};
pub use session::{ComputePreference, InferenceSession};
pub use tensor::{validate_shape, ModelTensor};
