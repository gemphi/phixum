//! GPU dispatch stubs for tensor operations.
//!
//! When the `gpu` feature is enabled, tensor operations can be dispatched
//! to the `ComputeBackend` for hardware-accelerated execution. This module
//! provides the dispatch interface and cfg-gated stubs indicating where
//! GPU acceleration would be applied.
//!
//! Currently, these are stub implementations that fall back to CPU computation.
//! Full GPU kernel implementations will be added in a future iteration.

use crate::error::PhiMlError;
use crate::training::tensor::Tensor;

/// Marker indicating that a GPU dispatch path is available.
///
/// When the `gpu` feature is enabled, tensor operations check this flag
/// to determine whether to dispatch to the GPU backend.
pub struct GpuDispatch {
    /// Whether GPU dispatch is currently active.
    pub active: bool,
}

impl GpuDispatch {
    /// Create a new GPU dispatch context.
    pub fn new() -> Self {
        Self { active: false }
    }

    /// Attempt to dispatch element-wise addition to GPU.
    ///
    /// Returns `None` if GPU dispatch is not available, indicating the
    /// caller should fall back to CPU computation.
    pub fn try_elementwise_add(
        &self,
        _a: &Tensor,
        _b: &Tensor,
    ) -> Option<Result<Tensor, PhiMlError>> {
        if !self.active {
            return None;
        }
        // GPU dispatch stub — would submit a compute shader here
        // For now, returns None to indicate CPU fallback
        None
    }

    /// Attempt to dispatch element-wise subtraction to GPU.
    pub fn try_elementwise_sub(
        &self,
        _a: &Tensor,
        _b: &Tensor,
    ) -> Option<Result<Tensor, PhiMlError>> {
        if !self.active {
            return None;
        }
        None
    }

    /// Attempt to dispatch element-wise multiplication to GPU.
    pub fn try_elementwise_mul(
        &self,
        _a: &Tensor,
        _b: &Tensor,
    ) -> Option<Result<Tensor, PhiMlError>> {
        if !self.active {
            return None;
        }
        None
    }

    /// Attempt to dispatch element-wise division to GPU.
    pub fn try_elementwise_div(
        &self,
        _a: &Tensor,
        _b: &Tensor,
    ) -> Option<Result<Tensor, PhiMlError>> {
        if !self.active {
            return None;
        }
        None
    }

    /// Attempt to dispatch matrix multiplication to GPU.
    ///
    /// Matrix multiplication is a prime candidate for GPU acceleration
    /// due to its high arithmetic intensity.
    pub fn try_matmul(&self, _a: &Tensor, _b: &Tensor) -> Option<Result<Tensor, PhiMlError>> {
        if !self.active {
            return None;
        }
        // GPU dispatch stub — would submit a matmul compute shader here
        None
    }

    /// Attempt to dispatch convolution forward pass to GPU.
    pub fn try_conv_forward(
        &self,
        _input: &Tensor,
        _kernel: &Tensor,
        _bias: &Tensor,
    ) -> Option<Result<Tensor, PhiMlError>> {
        if !self.active {
            return None;
        }
        // GPU dispatch stub — would submit a convolution compute shader here
        None
    }

    /// Attempt to dispatch convolution backward pass to GPU.
    pub fn try_conv_backward(
        &self,
        _grad_output: &Tensor,
        _input: &Tensor,
        _kernel: &Tensor,
    ) -> Option<Result<(Tensor, Tensor), PhiMlError>> {
        if !self.active {
            return None;
        }
        // GPU dispatch stub — would compute input and kernel gradients on GPU
        None
    }
}

impl Default for GpuDispatch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpu_dispatch_inactive_returns_none() {
        let dispatch = GpuDispatch::new();
        let a = Tensor::new(vec![1.0, 2.0], vec![2]).unwrap();
        let b = Tensor::new(vec![3.0, 4.0], vec![2]).unwrap();

        assert!(dispatch.try_elementwise_add(&a, &b).is_none());
        assert!(dispatch.try_elementwise_sub(&a, &b).is_none());
        assert!(dispatch.try_elementwise_mul(&a, &b).is_none());
        assert!(dispatch.try_elementwise_div(&a, &b).is_none());
        assert!(dispatch.try_matmul(&a, &b).is_none());
    }

    #[test]
    fn test_gpu_dispatch_default() {
        let dispatch = GpuDispatch::default();
        assert!(!dispatch.active);
    }
}
