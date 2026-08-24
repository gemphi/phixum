//! Tensor I/O types for ONNX model loading.
//!
//! Provides [`ModelTensor`] for passing data into and out of inference sessions,
//! along with shape validation utilities.

use crate::error::PhiMlError;

/// Maximum number of dimensions supported for model tensors.
pub const MAX_DIMENSIONS: usize = 5;

/// A multi-dimensional tensor for model input/output.
///
/// Stores f32 data in row-major order with a shape vector describing
/// the dimensions. Supports up to 5 dimensions.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelTensor {
    /// Flat f32 data in row-major order.
    pub data: Vec<f32>,
    /// Shape of the tensor (e.g., `[batch, channels, height, width]`).
    pub shape: Vec<usize>,
}

impl ModelTensor {
    /// Create a new tensor with the given data and shape.
    ///
    /// Returns an error if:
    /// - The shape has more than 5 dimensions
    /// - The product of shape dimensions does not match the data length
    /// - Any dimension is zero
    pub fn new(data: Vec<f32>, shape: Vec<usize>) -> Result<Self, PhiMlError> {
        if shape.len() > MAX_DIMENSIONS {
            return Err(PhiMlError::Config {
                operation: "ModelTensor::new".to_string(),
                message: format!(
                    "shape has {} dimensions, maximum supported is {}",
                    shape.len(),
                    MAX_DIMENSIONS
                ),
            });
        }

        if shape.is_empty() {
            return Err(PhiMlError::Config {
                operation: "ModelTensor::new".to_string(),
                message: "shape must have at least one dimension".to_string(),
            });
        }

        if shape.iter().any(|&d| d == 0) {
            return Err(PhiMlError::Config {
                operation: "ModelTensor::new".to_string(),
                message: format!(
                    "shape contains zero dimension: {:?}",
                    shape
                ),
            });
        }

        let expected_len: usize = shape.iter().product();
        if data.len() != expected_len {
            return Err(PhiMlError::Config {
                operation: "ModelTensor::new".to_string(),
                message: format!(
                    "data length {} does not match shape {:?} (expected {})",
                    data.len(),
                    shape,
                    expected_len
                ),
            });
        }

        Ok(Self { data, shape })
    }

    /// Returns the total number of elements in this tensor.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns true if the tensor has no elements.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns the number of dimensions (rank) of this tensor.
    pub fn rank(&self) -> usize {
        self.shape.len()
    }
}

/// Validate that a provided tensor shape matches the declared (expected) shape.
///
/// Returns `Ok(())` if shapes match in rank and all dimensions.
/// Returns an error reporting expected vs provided shape on mismatch.
pub fn validate_shape(declared: &[usize], provided: &[usize]) -> Result<(), PhiMlError> {
    if declared.len() != provided.len() {
        return Err(PhiMlError::Config {
            operation: "validate_shape".to_string(),
            message: format!(
                "shape rank mismatch: expected {:?} (rank {}), provided {:?} (rank {})",
                declared,
                declared.len(),
                provided,
                provided.len()
            ),
        });
    }

    for (i, (expected, actual)) in declared.iter().zip(provided.iter()).enumerate() {
        if expected != actual {
            return Err(PhiMlError::Config {
                operation: "validate_shape".to_string(),
                message: format!(
                    "shape mismatch at dimension {}: expected {:?}, provided {:?}",
                    i, declared, provided
                ),
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_creation_valid() {
        let tensor = ModelTensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3]).unwrap();
        assert_eq!(tensor.len(), 6);
        assert_eq!(tensor.rank(), 2);
        assert!(!tensor.is_empty());
    }

    #[test]
    fn test_tensor_creation_too_many_dims() {
        let data = vec![1.0; 64];
        let shape = vec![2, 2, 2, 2, 2, 2]; // 6 dims, exceeds MAX_DIMENSIONS
        let result = ModelTensor::new(data, shape);
        assert!(result.is_err());
    }

    #[test]
    fn test_tensor_creation_zero_dim() {
        let result = ModelTensor::new(vec![], vec![0, 3]);
        assert!(result.is_err());
    }

    #[test]
    fn test_tensor_creation_data_shape_mismatch() {
        let result = ModelTensor::new(vec![1.0, 2.0, 3.0], vec![2, 3]);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_shape_matching() {
        assert!(validate_shape(&[2, 3, 4], &[2, 3, 4]).is_ok());
    }

    #[test]
    fn test_validate_shape_rank_mismatch() {
        let result = validate_shape(&[2, 3], &[2, 3, 4]);
        assert!(result.is_err());
        let err_msg = format!("{}", result.unwrap_err());
        assert!(err_msg.contains("rank"));
    }

    #[test]
    fn test_validate_shape_dimension_mismatch() {
        let result = validate_shape(&[2, 3, 4], &[2, 5, 4]);
        assert!(result.is_err());
        let err_msg = format!("{}", result.unwrap_err());
        assert!(err_msg.contains("expected"));
        assert!(err_msg.contains("provided"));
    }
}
