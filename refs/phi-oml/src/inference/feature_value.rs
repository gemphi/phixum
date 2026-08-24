//! MLFeatureValue — tagged union representing typed input/output values for model inference.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tagged union representing typed input/output values for model inference.
///
/// Each variant corresponds to a supported feature type in the inference pipeline.
/// The enum is `#[non_exhaustive]` to allow future extension without breaking changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MLFeatureValue {
    /// A 64-bit floating-point scalar.
    Double(f64),
    /// A 32-bit floating-point scalar.
    Float(f32),
    /// A 64-bit signed integer scalar.
    Int(i64),
    /// A UTF-8 string value.
    String(String),
    /// A multi-dimensional array with shape metadata.
    MultiArray {
        /// Flattened array data in row-major order.
        data: Vec<f64>,
        /// Shape dimensions (e.g., `[3, 224, 224]` for a 3-channel image tensor).
        shape: Vec<usize>,
    },
    /// A key-value mapping of named feature values (recursive).
    Dictionary(HashMap<String, MLFeatureValue>),
    /// An image with width, height, and raw pixel data.
    Image {
        /// Image width in pixels.
        width: u32,
        /// Image height in pixels.
        height: u32,
        /// Raw pixel data (RGBA or grayscale depending on context).
        data: Vec<u8>,
    },
    /// An ordered sequence of feature values (recursive).
    Sequence(Vec<MLFeatureValue>),
}
