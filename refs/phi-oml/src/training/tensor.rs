//! Differentiable tensor type for the portable training graph.
//!
//! Provides f32 tensors with shape tracking (up to rank-4), optional gradient
//! buffers, and element-wise operations that return new tensors.

use crate::error::PhiMlError;

/// A differentiable tensor supporting up to rank-4 dimensions.
///
/// Each tensor holds f32 data, a shape descriptor, an optional gradient buffer,
/// and a flag indicating whether gradient tracking is enabled.
#[derive(Debug, Clone)]
pub struct Tensor {
    /// Flat f32 data in row-major order.
    pub(crate) data: Vec<f32>,
    /// Shape dimensions (up to rank-4).
    pub(crate) shape: Vec<usize>,
    /// Optional gradient buffer (same shape as data).
    pub(crate) grad: Option<Vec<f32>>,
    /// Whether this tensor participates in gradient computation.
    pub(crate) requires_grad: bool,
}

impl Tensor {
    /// Create a new tensor with the given data and shape.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if:
    /// - The shape has more than 4 dimensions
    /// - The product of shape dimensions does not match data length
    pub fn new(data: Vec<f32>, shape: Vec<usize>) -> Result<Self, PhiMlError> {
        if shape.len() > 4 {
            return Err(PhiMlError::Config {
                operation: "Tensor::new".to_string(),
                message: format!("Shape rank {} exceeds maximum of 4 dimensions", shape.len()),
            });
        }

        let expected_len: usize = shape.iter().product();
        if expected_len != data.len() {
            return Err(PhiMlError::Config {
                operation: "Tensor::new".to_string(),
                message: format!(
                    "Shape {:?} expects {} elements but got {}",
                    shape,
                    expected_len,
                    data.len()
                ),
            });
        }

        Ok(Self {
            data,
            shape,
            grad: None,
            requires_grad: false,
        })
    }

    /// Create a tensor filled with zeros.
    pub fn zeros(shape: Vec<usize>) -> Result<Self, PhiMlError> {
        let len: usize = shape.iter().product();
        Self::new(vec![0.0; len], shape)
    }

    /// Create a tensor filled with ones.
    pub fn ones(shape: Vec<usize>) -> Result<Self, PhiMlError> {
        let len: usize = shape.iter().product();
        Self::new(vec![1.0; len], shape)
    }

    /// Enable gradient tracking for this tensor.
    pub fn with_grad(mut self) -> Self {
        self.requires_grad = true;
        self.grad = Some(vec![0.0; self.data.len()]);
        self
    }

    /// Set whether this tensor requires gradient computation.
    pub fn set_requires_grad(&mut self, requires: bool) {
        self.requires_grad = requires;
        if requires && self.grad.is_none() {
            self.grad = Some(vec![0.0; self.data.len()]);
        } else if !requires {
            self.grad = None;
        }
    }

    /// Get the tensor data as a slice.
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Get mutable access to the tensor data.
    pub fn data_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }

    /// Get the tensor shape.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Get the total number of elements.
    pub fn numel(&self) -> usize {
        self.data.len()
    }

    /// Get the gradient buffer, if available.
    pub fn grad(&self) -> Option<&[f32]> {
        self.grad.as_deref()
    }

    /// Get mutable access to the gradient buffer.
    pub fn grad_mut(&mut self) -> Option<&mut Vec<f32>> {
        self.grad.as_mut()
    }

    /// Whether this tensor requires gradient computation.
    pub fn requires_grad(&self) -> bool {
        self.requires_grad
    }

    /// Zero out the gradient buffer.
    pub fn zero_grad(&mut self) {
        if let Some(ref mut g) = self.grad {
            g.iter_mut().for_each(|v| *v = 0.0);
        }
    }

    /// Element-wise addition. Returns a new tensor.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if shapes do not match.
    pub fn add(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.check_shape_match(other, "add")?;
        let data: Vec<f32> = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a + b)
            .collect();
        let mut result = Tensor {
            data,
            shape: self.shape.clone(),
            grad: None,
            requires_grad: false,
        };
        check_nan_inf(&result.data, "add")?;
        if self.requires_grad || other.requires_grad {
            result = result.with_grad();
        }
        Ok(result)
    }

    /// Element-wise subtraction. Returns a new tensor.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if shapes do not match.
    pub fn sub(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.check_shape_match(other, "sub")?;
        let data: Vec<f32> = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a - b)
            .collect();
        let mut result = Tensor {
            data,
            shape: self.shape.clone(),
            grad: None,
            requires_grad: false,
        };
        check_nan_inf(&result.data, "sub")?;
        if self.requires_grad || other.requires_grad {
            result = result.with_grad();
        }
        Ok(result)
    }

    /// Element-wise multiplication. Returns a new tensor.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if shapes do not match.
    pub fn mul(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.check_shape_match(other, "mul")?;
        let data: Vec<f32> = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a * b)
            .collect();
        let mut result = Tensor {
            data,
            shape: self.shape.clone(),
            grad: None,
            requires_grad: false,
        };
        check_nan_inf(&result.data, "mul")?;
        if self.requires_grad || other.requires_grad {
            result = result.with_grad();
        }
        Ok(result)
    }

    /// Element-wise division. Returns a new tensor.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if shapes do not match or if NaN/Inf is produced.
    pub fn div(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.check_shape_match(other, "div")?;
        let data: Vec<f32> = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| a / b)
            .collect();
        let mut result = Tensor {
            data,
            shape: self.shape.clone(),
            grad: None,
            requires_grad: false,
        };
        check_nan_inf(&result.data, "div")?;
        if self.requires_grad || other.requires_grad {
            result = result.with_grad();
        }
        Ok(result)
    }

    /// Matrix multiplication of two 2D tensors.
    ///
    /// Computes `self @ other` where self is (M, K) and other is (K, N),
    /// producing an (M, N) result.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if tensors are not 2D or inner dimensions don't match.
    pub fn matmul(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        if self.shape.len() != 2 || other.shape.len() != 2 {
            return Err(PhiMlError::Runtime {
                operation: "matmul".to_string(),
                cause: format!(
                    "matmul requires 2D tensors, got shapes {:?} and {:?}",
                    self.shape, other.shape
                ),
            });
        }

        let m = self.shape[0];
        let k = self.shape[1];
        let k2 = other.shape[0];
        let n = other.shape[1];

        if k != k2 {
            return Err(PhiMlError::Runtime {
                operation: "matmul".to_string(),
                cause: format!(
                    "Inner dimensions don't match: ({}, {}) @ ({}, {})",
                    m, k, k2, n
                ),
            });
        }

        let mut data = vec![0.0f32; m * n];
        for i in 0..m {
            for j in 0..n {
                let mut sum = 0.0f32;
                for p in 0..k {
                    sum += self.data[i * k + p] * other.data[p * n + j];
                }
                data[i * n + j] = sum;
            }
        }

        let mut result = Tensor {
            data,
            shape: vec![m, n],
            grad: None,
            requires_grad: false,
        };
        check_nan_inf(&result.data, "matmul")?;
        if self.requires_grad || other.requires_grad {
            result = result.with_grad();
        }
        Ok(result)
    }

    /// Scalar multiplication.
    pub fn scale(&self, scalar: f32) -> Result<Tensor, PhiMlError> {
        let data: Vec<f32> = self.data.iter().map(|v| v * scalar).collect();
        let mut result = Tensor {
            data,
            shape: self.shape.clone(),
            grad: None,
            requires_grad: self.requires_grad,
        };
        check_nan_inf(&result.data, "scale")?;
        if self.requires_grad {
            result = result.with_grad();
        }
        Ok(result)
    }

    /// Check that two tensors have matching shapes.
    fn check_shape_match(&self, other: &Tensor, op: &str) -> Result<(), PhiMlError> {
        if self.shape != other.shape {
            return Err(PhiMlError::Runtime {
                operation: op.to_string(),
                cause: format!("Shape mismatch: {:?} vs {:?}", self.shape, other.shape),
            });
        }
        Ok(())
    }
}

/// Check a data buffer for NaN or Inf values.
///
/// Returns `PhiMlError::Runtime` if any NaN or Inf is detected, identifying
/// the operation that produced the invalid value.
pub fn check_nan_inf(data: &[f32], operation: &str) -> Result<(), PhiMlError> {
    for (i, &val) in data.iter().enumerate() {
        if val.is_nan() {
            return Err(PhiMlError::Runtime {
                operation: operation.to_string(),
                cause: format!("NaN detected at index {}", i),
            });
        }
        if val.is_infinite() {
            return Err(PhiMlError::Runtime {
                operation: operation.to_string(),
                cause: format!("Inf detected at index {}", i),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_creation() {
        let t = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]).unwrap();
        assert_eq!(t.shape(), &[2, 2]);
        assert_eq!(t.numel(), 4);
    }

    #[test]
    fn test_tensor_shape_mismatch() {
        let result = Tensor::new(vec![1.0, 2.0, 3.0], vec![2, 2]);
        assert!(result.is_err());
    }

    #[test]
    fn test_tensor_rank_limit() {
        let result = Tensor::new(vec![1.0], vec![1, 1, 1, 1, 1]);
        assert!(result.is_err());
    }

    #[test]
    fn test_element_wise_add() {
        let a = Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap();
        let b = Tensor::new(vec![4.0, 5.0, 6.0], vec![3]).unwrap();
        let c = a.add(&b).unwrap();
        assert_eq!(c.data(), &[5.0, 7.0, 9.0]);
    }

    #[test]
    fn test_element_wise_sub() {
        let a = Tensor::new(vec![4.0, 5.0, 6.0], vec![3]).unwrap();
        let b = Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap();
        let c = a.sub(&b).unwrap();
        assert_eq!(c.data(), &[3.0, 3.0, 3.0]);
    }

    #[test]
    fn test_element_wise_mul() {
        let a = Tensor::new(vec![2.0, 3.0], vec![2]).unwrap();
        let b = Tensor::new(vec![4.0, 5.0], vec![2]).unwrap();
        let c = a.mul(&b).unwrap();
        assert_eq!(c.data(), &[8.0, 15.0]);
    }

    #[test]
    fn test_element_wise_div() {
        let a = Tensor::new(vec![10.0, 20.0], vec![2]).unwrap();
        let b = Tensor::new(vec![2.0, 5.0], vec![2]).unwrap();
        let c = a.div(&b).unwrap();
        assert_eq!(c.data(), &[5.0, 4.0]);
    }

    #[test]
    fn test_matmul() {
        // [1, 2] @ [5, 6] = [1*5+2*7, 1*6+2*8] = [19, 22]
        // [3, 4]   [7, 8]   [3*5+4*7, 3*6+4*8]   [43, 50]
        let a = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]).unwrap();
        let b = Tensor::new(vec![5.0, 6.0, 7.0, 8.0], vec![2, 2]).unwrap();
        let c = a.matmul(&b).unwrap();
        assert_eq!(c.shape(), &[2, 2]);
        assert_eq!(c.data(), &[19.0, 22.0, 43.0, 50.0]);
    }

    #[test]
    fn test_matmul_non_square() {
        // (2,3) @ (3,1) = (2,1)
        let a = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3]).unwrap();
        let b = Tensor::new(vec![1.0, 1.0, 1.0], vec![3, 1]).unwrap();
        let c = a.matmul(&b).unwrap();
        assert_eq!(c.shape(), &[2, 1]);
        assert_eq!(c.data(), &[6.0, 15.0]);
    }

    #[test]
    fn test_nan_detection() {
        let a = Tensor::new(vec![0.0], vec![1]).unwrap();
        let b = Tensor::new(vec![0.0], vec![1]).unwrap();
        let result = a.div(&b);
        assert!(result.is_err());
    }

    #[test]
    fn test_inf_detection() {
        let a = Tensor::new(vec![1.0], vec![1]).unwrap();
        let b = Tensor::new(vec![0.0], vec![1]).unwrap();
        let result = a.div(&b);
        assert!(result.is_err());
    }

    #[test]
    fn test_gradient_tracking() {
        let t = Tensor::new(vec![1.0, 2.0], vec![2]).unwrap().with_grad();
        assert!(t.requires_grad());
        assert_eq!(t.grad(), Some(&[0.0, 0.0][..]));
    }
}
