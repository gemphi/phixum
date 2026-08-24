//! Extended tensor operations for MLCompute parity.
//!
//! Provides a [`Tensor`] struct supporting f32 and f16 data types with arbitrary
//! shapes and strides. Implements element-wise, matrix, reduction, and in-place
//! operations with shape validation.
//!
//! This module is the phi-ml equivalent of Apple's MLCTensor — a multi-dimensional
//! array with dtype, device placement, and autograd support.

use crate::compute::device::ComputeDevice;
use crate::error::PhiMlError;
use half::f16;
use serde::{Deserialize, Serialize};

// ─── DType ──────────────────────────────────────────────────────────────────

/// Numeric data type for tensor storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DType {
    /// 32-bit floating point (4 bytes per element).
    F32,
    /// 16-bit floating point (2 bytes per element).
    F16,
}

impl DType {
    /// Returns the size in bytes of a single element of this dtype.
    pub fn element_size(self) -> usize {
        match self {
            DType::F32 => 4,
            DType::F16 => 2,
        }
    }
}

// ─── Tensor ─────────────────────────────────────────────────────────────────

/// A multi-dimensional array with dtype, device placement, and autograd support.
///
/// Data is stored as raw bytes in a `Vec<u8>` and interpreted based on [`DType`].
/// Strides are computed automatically from shape in row-major (C-contiguous) order.
#[derive(Debug, Clone)]
pub struct Tensor {
    /// Raw byte storage for tensor data.
    pub(crate) data: Vec<u8>,
    /// Shape of the tensor (e.g., [2, 3] for a 2x3 matrix).
    pub(crate) shape: Vec<usize>,
    /// Strides in elements (not bytes) for each dimension.
    pub(crate) strides: Vec<usize>,
    /// Data type of the tensor elements.
    pub(crate) dtype: DType,
    /// Device where the tensor resides.
    pub(crate) device: ComputeDevice,
    /// Gradient tensor for autograd (populated during backward pass).
    pub(crate) grad: Option<Box<Tensor>>,
    /// Whether this tensor participates in gradient computation.
    pub(crate) requires_grad: bool,
}

impl Tensor {
    // ─── Constructors ───────────────────────────────────────────────────

    /// Create a new f32 tensor on the specified device.
    ///
    /// # Errors
    /// Returns `PhiMlError::Runtime` if data length doesn't match the product of shape dimensions.
    pub fn new_f32(data: Vec<f32>, shape: Vec<usize>, device: ComputeDevice) -> Result<Self, PhiMlError> {
        let numel: usize = shape.iter().product();
        if data.len() != numel {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::new_f32".to_string(),
                cause: format!(
                    "data length {} does not match shape {:?} (expected {} elements)",
                    data.len(),
                    shape,
                    numel
                ),
            });
        }

        let strides = compute_strides(&shape);
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();

        Ok(Self {
            data: bytes,
            shape,
            strides,
            dtype: DType::F32,
            device,
            grad: None,
            requires_grad: false,
        })
    }

    /// Create a new f16 tensor on the specified device.
    ///
    /// # Errors
    /// Returns `PhiMlError::Runtime` if data length doesn't match the product of shape dimensions.
    pub fn new_f16(data: Vec<u16>, shape: Vec<usize>, device: ComputeDevice) -> Result<Self, PhiMlError> {
        let numel: usize = shape.iter().product();
        if data.len() != numel {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::new_f16".to_string(),
                cause: format!(
                    "data length {} does not match shape {:?} (expected {} elements)",
                    data.len(),
                    shape,
                    numel
                ),
            });
        }

        let strides = compute_strides(&shape);
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();

        Ok(Self {
            data: bytes,
            shape,
            strides,
            dtype: DType::F16,
            device,
            grad: None,
            requires_grad: false,
        })
    }

    // ─── Accessors ──────────────────────────────────────────────────────

    /// Returns the shape of the tensor.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Returns the strides of the tensor (in elements).
    pub fn strides(&self) -> &[usize] {
        &self.strides
    }

    /// Returns the data type of the tensor.
    pub fn dtype(&self) -> DType {
        self.dtype
    }

    /// Returns the device where the tensor resides.
    pub fn device(&self) -> ComputeDevice {
        self.device
    }

    /// Returns the total number of elements in the tensor.
    pub fn numel(&self) -> usize {
        self.shape.iter().product()
    }

    /// Returns the number of dimensions (rank) of the tensor.
    pub fn ndim(&self) -> usize {
        self.shape.len()
    }

    /// Returns whether this tensor requires gradient computation.
    pub fn requires_grad(&self) -> bool {
        self.requires_grad
    }

    /// Set whether this tensor requires gradient computation.
    pub fn set_requires_grad(&mut self, requires_grad: bool) {
        self.requires_grad = requires_grad;
    }

    /// Returns a reference to the gradient tensor, if computed.
    pub fn grad(&self) -> Option<&Tensor> {
        self.grad.as_deref()
    }

    /// Extract f32 data from the tensor.
    ///
    /// # Panics
    /// Panics if the tensor dtype is not F32.
    pub fn to_f32_vec(&self) -> Vec<f32> {
        assert_eq!(self.dtype, DType::F32, "Tensor is not F32");
        self.data
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect()
    }

    /// Extract f16 data from the tensor as raw u16 bits.
    ///
    /// # Panics
    /// Panics if the tensor dtype is not F16.
    pub fn to_f16_vec(&self) -> Vec<u16> {
        assert_eq!(self.dtype, DType::F16, "Tensor is not F16");
        self.data
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect()
    }

    /// Extract f16 data as f32 values (with conversion).
    ///
    /// # Panics
    /// Panics if the tensor dtype is not F16.
    pub fn to_f16_as_f32_vec(&self) -> Vec<f32> {
        assert_eq!(self.dtype, DType::F16, "Tensor is not F16");
        self.data
            .chunks_exact(2)
            .map(|chunk| {
                let bits = u16::from_le_bytes([chunk[0], chunk[1]]);
                f16::from_bits(bits).to_f32()
            })
            .collect()
    }

    // ─── Element-wise Operations ────────────────────────────────────────

    /// Element-wise addition.
    pub fn add(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.binary_op(other, "add", |a, b| a + b)
    }

    /// Element-wise subtraction.
    pub fn sub(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.binary_op(other, "sub", |a, b| a - b)
    }

    /// Element-wise multiplication.
    pub fn mul(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.binary_op(other, "mul", |a, b| a * b)
    }

    /// Element-wise division.
    pub fn div(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        self.binary_op(other, "div", |a, b| a / b)
    }

    /// Element-wise exponential.
    pub fn exp(&self) -> Result<Tensor, PhiMlError> {
        self.unary_op("exp", f32::exp)
    }

    /// Element-wise natural logarithm.
    pub fn log(&self) -> Result<Tensor, PhiMlError> {
        self.unary_op("log", f32::ln)
    }

    /// Element-wise square root.
    pub fn sqrt(&self) -> Result<Tensor, PhiMlError> {
        self.unary_op("sqrt", f32::sqrt)
    }

    // ─── Matrix Operations ──────────────────────────────────────────────

    /// Matrix multiplication.
    ///
    /// For 2D tensors: standard matrix multiply [M,K] x [K,N] -> [M,N].
    /// Both tensors must be F32 dtype.
    pub fn matmul(&self, other: &Tensor) -> Result<Tensor, PhiMlError> {
        if self.dtype != DType::F32 || other.dtype != DType::F32 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::matmul".to_string(),
                cause: "matmul currently only supports F32 tensors".to_string(),
            });
        }

        if self.ndim() != 2 || other.ndim() != 2 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::matmul".to_string(),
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
                operation: "Tensor::matmul".to_string(),
                cause: format!(
                    "incompatible shapes for matmul: [{}, {}] x [{}, {}]",
                    m, k, k2, n
                ),
            });
        }

        let a = self.to_f32_vec();
        let b = other.to_f32_vec();
        let mut result = vec![0.0f32; m * n];

        for i in 0..m {
            for j in 0..n {
                let mut sum = 0.0f32;
                for p in 0..k {
                    sum += a[i * k + p] * b[p * n + j];
                }
                result[i * n + j] = sum;
            }
        }

        Tensor::new_f32(result, vec![m, n], self.device)
    }

    /// Transpose two dimensions of the tensor.
    ///
    /// For a 2D tensor, this swaps rows and columns.
    pub fn transpose(&self, dim0: usize, dim1: usize) -> Result<Tensor, PhiMlError> {
        if dim0 >= self.ndim() || dim1 >= self.ndim() {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::transpose".to_string(),
                cause: format!(
                    "dimension indices ({}, {}) out of range for tensor with {} dimensions",
                    dim0, dim1, self.ndim()
                ),
            });
        }

        if dim0 == dim1 {
            return Ok(self.clone());
        }

        let mut new_shape = self.shape.clone();
        new_shape.swap(dim0, dim1);

        let mut new_strides = self.strides.clone();
        new_strides.swap(dim0, dim1);

        // Reorder data according to new strides
        let numel = self.numel();
        let data_f32 = self.get_f32_data()?;
        let mut result = vec![0.0f32; numel];

        for idx in 0..numel {
            // Convert flat index to multi-dimensional index in output
            let mut remaining = idx;
            let out_strides = compute_strides(&new_shape);
            let mut out_coords = vec![0usize; self.ndim()];
            for d in 0..self.ndim() {
                out_coords[d] = remaining / out_strides[d];
                remaining %= out_strides[d];
            }

            // Map output coords back to input coords (swap dim0 and dim1)
            let mut in_coords = out_coords.clone();
            in_coords.swap(dim0, dim1);

            // Compute input flat index
            let in_idx: usize = in_coords
                .iter()
                .zip(self.strides.iter())
                .map(|(c, s)| c * s)
                .sum();

            result[idx] = data_f32[in_idx];
        }

        Tensor::new_f32(result, new_shape, self.device)
    }

    /// Reshape the tensor to a new shape.
    ///
    /// The total number of elements must remain the same.
    pub fn reshape(&self, new_shape: Vec<usize>) -> Result<Tensor, PhiMlError> {
        let new_numel: usize = new_shape.iter().product();
        if new_numel != self.numel() {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::reshape".to_string(),
                cause: format!(
                    "cannot reshape tensor of {} elements to shape {:?} ({} elements)",
                    self.numel(),
                    new_shape,
                    new_numel
                ),
            });
        }

        let new_strides = compute_strides(&new_shape);
        Ok(Tensor {
            data: self.data.clone(),
            shape: new_shape,
            strides: new_strides,
            dtype: self.dtype,
            device: self.device,
            grad: None,
            requires_grad: self.requires_grad,
        })
    }

    /// Broadcast the tensor to a target shape.
    ///
    /// Dimensions of size 1 can be broadcast to any size. The tensor must be
    /// broadcastable to the target shape (same ndim, each dim either matches or is 1).
    pub fn broadcast_to(&self, target_shape: &[usize]) -> Result<Tensor, PhiMlError> {
        if target_shape.len() < self.ndim() {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::broadcast_to".to_string(),
                cause: format!(
                    "cannot broadcast shape {:?} to {:?}: target has fewer dimensions",
                    self.shape, target_shape
                ),
            });
        }

        // Pad shape with leading 1s if needed
        let pad = target_shape.len() - self.ndim();
        let mut padded_shape = vec![1usize; pad];
        padded_shape.extend_from_slice(&self.shape);

        // Validate broadcast compatibility
        for (i, (&src, &tgt)) in padded_shape.iter().zip(target_shape.iter()).enumerate() {
            if src != tgt && src != 1 {
                return Err(PhiMlError::Runtime {
                    operation: "Tensor::broadcast_to".to_string(),
                    cause: format!(
                        "cannot broadcast dimension {} from size {} to {}",
                        i, src, tgt
                    ),
                });
            }
        }

        let src_data = self.get_f32_data()?;
        let target_numel: usize = target_shape.iter().product();
        let mut result = vec![0.0f32; target_numel];
        let target_strides = compute_strides(target_shape);
        let padded_strides = compute_strides(&padded_shape);

        for idx in 0..target_numel {
            // Convert flat index to multi-dimensional coords in target
            let mut remaining = idx;
            let mut src_idx = 0usize;
            for d in 0..target_shape.len() {
                let coord = remaining / target_strides[d];
                remaining %= target_strides[d];

                // Map to source coordinate (wrap if broadcast dimension)
                let src_coord = if padded_shape[d] == 1 { 0 } else { coord };
                src_idx += src_coord * padded_strides[d];
            }
            result[idx] = src_data[src_idx];
        }

        Tensor::new_f32(result, target_shape.to_vec(), self.device)
    }

    // ─── Reduction Operations ───────────────────────────────────────────

    /// Sum along an axis (or all elements if axis is None).
    pub fn sum(&self, axis: Option<usize>) -> Result<Tensor, PhiMlError> {
        self.reduce_op(axis, "sum", |values| values.iter().sum())
    }

    /// Mean along an axis (or all elements if axis is None).
    pub fn mean(&self, axis: Option<usize>) -> Result<Tensor, PhiMlError> {
        self.reduce_op(axis, "mean", |values| {
            if values.is_empty() {
                0.0
            } else {
                values.iter().sum::<f32>() / values.len() as f32
            }
        })
    }

    /// Max along an axis (or all elements if axis is None).
    pub fn max(&self, axis: Option<usize>) -> Result<Tensor, PhiMlError> {
        self.reduce_op(axis, "max", |values| {
            values.iter().copied().fold(f32::NEG_INFINITY, f32::max)
        })
    }

    /// Min along an axis (or all elements if axis is None).
    pub fn min(&self, axis: Option<usize>) -> Result<Tensor, PhiMlError> {
        self.reduce_op(axis, "min", |values| {
            values.iter().copied().fold(f32::INFINITY, f32::min)
        })
    }

    // ─── In-place Operations ────────────────────────────────────────────

    /// In-place element-wise addition.
    pub fn add_inplace(&mut self, other: &Tensor) -> Result<(), PhiMlError> {
        self.inplace_binary_op(other, "add_inplace", |a, b| a + b)
    }

    /// In-place element-wise multiplication.
    pub fn mul_inplace(&mut self, other: &Tensor) -> Result<(), PhiMlError> {
        self.inplace_binary_op(other, "mul_inplace", |a, b| a * b)
    }

    /// In-place scalar multiplication (scale all elements).
    pub fn scale_inplace(&mut self, scalar: f32) -> Result<(), PhiMlError> {
        match self.dtype {
            DType::F32 => {
                let mut values = self.to_f32_vec();
                for v in values.iter_mut() {
                    *v *= scalar;
                }
                self.data = values.iter().flat_map(|v| v.to_le_bytes()).collect();
                Ok(())
            }
            DType::F16 => {
                let values: Vec<f32> = self.to_f16_as_f32_vec();
                let scaled: Vec<u8> = values
                    .iter()
                    .map(|v| f16::from_f32(*v * scalar))
                    .flat_map(|v| v.to_le_bytes())
                    .collect();
                self.data = scaled;
                Ok(())
            }
        }
    }

    // ─── Convolution Operations ────────────────────────────────────────

    /// 2D convolution forward pass.
    ///
    /// Input shape: [batch, channels_in, height, width]
    /// Kernel shape: [channels_out, channels_in, kH, kW]
    /// Returns output shape: [batch, channels_out, out_h, out_w]
    ///
    /// where out_h = (height + 2*padding.0 - kH) / stride.0 + 1
    ///       out_w = (width + 2*padding.1 - kW) / stride.1 + 1
    pub fn conv2d(
        &self,
        kernel: &Tensor,
        stride: (usize, usize),
        padding: (usize, usize),
    ) -> Result<Tensor, PhiMlError> {
        if self.dtype != DType::F32 || kernel.dtype != DType::F32 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d".to_string(),
                cause: "conv2d currently only supports F32 tensors".to_string(),
            });
        }

        if self.ndim() != 4 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d".to_string(),
                cause: format!(
                    "input must be 4D [batch, channels_in, height, width], got shape {:?}",
                    self.shape
                ),
            });
        }

        if kernel.ndim() != 4 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d".to_string(),
                cause: format!(
                    "kernel must be 4D [channels_out, channels_in, kH, kW], got shape {:?}",
                    kernel.shape
                ),
            });
        }

        let batch = self.shape[0];
        let channels_in = self.shape[1];
        let height = self.shape[2];
        let width = self.shape[3];

        let channels_out = kernel.shape[0];
        let kernel_cin = kernel.shape[1];
        let kh = kernel.shape[2];
        let kw = kernel.shape[3];

        if channels_in != kernel_cin {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d".to_string(),
                cause: format!(
                    "input channels {} does not match kernel channels_in {}",
                    channels_in, kernel_cin
                ),
            });
        }

        if stride.0 == 0 || stride.1 == 0 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d".to_string(),
                cause: "stride must be non-zero".to_string(),
            });
        }

        let padded_h = height + 2 * padding.0;
        let padded_w = width + 2 * padding.1;

        if padded_h < kh || padded_w < kw {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d".to_string(),
                cause: format!(
                    "padded input size ({}, {}) is smaller than kernel size ({}, {})",
                    padded_h, padded_w, kh, kw
                ),
            });
        }

        let out_h = (padded_h - kh) / stride.0 + 1;
        let out_w = (padded_w - kw) / stride.1 + 1;

        // GPU dispatch stub
        if self.device == ComputeDevice::Gpu {
            // TODO: Dispatch to wgpu compute shader for conv2d
            // For now, fall through to CPU implementation
        }

        let input_data = self.to_f32_vec();
        let kernel_data = kernel.to_f32_vec();

        let out_numel = batch * channels_out * out_h * out_w;
        let mut output = vec![0.0f32; out_numel];

        for b in 0..batch {
            for co in 0..channels_out {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let mut sum = 0.0f32;
                        for ci in 0..channels_in {
                            for fh in 0..kh {
                                for fw in 0..kw {
                                    let ih = oh * stride.0 + fh;
                                    let iw = ow * stride.1 + fw;

                                    // Account for padding
                                    let real_ih = ih as isize - padding.0 as isize;
                                    let real_iw = iw as isize - padding.1 as isize;

                                    if real_ih >= 0
                                        && real_ih < height as isize
                                        && real_iw >= 0
                                        && real_iw < width as isize
                                    {
                                        let input_idx = b * (channels_in * height * width)
                                            + ci * (height * width)
                                            + (real_ih as usize) * width
                                            + real_iw as usize;
                                        let kernel_idx = co * (kernel_cin * kh * kw)
                                            + ci * (kh * kw)
                                            + fh * kw
                                            + fw;
                                        sum += input_data[input_idx] * kernel_data[kernel_idx];
                                    }
                                }
                            }
                        }
                        let out_idx = b * (channels_out * out_h * out_w)
                            + co * (out_h * out_w)
                            + oh * out_w
                            + ow;
                        output[out_idx] = sum;
                    }
                }
            }
        }

        let mut result = Tensor::new_f32(output, vec![batch, channels_out, out_h, out_w], self.device)?;
        result.requires_grad = self.requires_grad || kernel.requires_grad;
        Ok(result)
    }

    /// Backward pass for conv2d, computing gradients with respect to input and kernel.
    ///
    /// Given the gradient of the loss with respect to the conv2d output (`grad_output`),
    /// computes:
    /// - `input_grad`: gradient with respect to the input tensor (self)
    /// - `kernel_grad`: gradient with respect to the kernel tensor
    ///
    /// `self` is the original input tensor used in the forward pass.
    /// `grad_output` shape: [batch, channels_out, out_h, out_w]
    /// Returns (input_grad, kernel_grad).
    pub fn conv2d_backward(
        &self,
        grad_output: &Tensor,
        kernel: &Tensor,
        stride: (usize, usize),
        padding: (usize, usize),
    ) -> Result<(Tensor, Tensor), PhiMlError> {
        if self.dtype != DType::F32 || grad_output.dtype != DType::F32 || kernel.dtype != DType::F32 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d_backward".to_string(),
                cause: "conv2d_backward currently only supports F32 tensors".to_string(),
            });
        }

        if self.ndim() != 4 || grad_output.ndim() != 4 || kernel.ndim() != 4 {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::conv2d_backward".to_string(),
                cause: "all tensors must be 4D".to_string(),
            });
        }

        let batch = self.shape[0];
        let channels_in = self.shape[1];
        let height = self.shape[2];
        let width = self.shape[3];

        let channels_out = kernel.shape[0];
        let kh = kernel.shape[2];
        let kw = kernel.shape[3];

        let out_h = grad_output.shape[2];
        let out_w = grad_output.shape[3];

        // GPU dispatch stub
        if self.device == ComputeDevice::Gpu {
            // TODO: Dispatch to wgpu compute shader for conv2d backward
            // For now, fall through to CPU implementation
        }

        let input_data = self.to_f32_vec();
        let grad_output_data = grad_output.to_f32_vec();
        let kernel_data = kernel.to_f32_vec();

        // Compute input gradient
        let mut input_grad = vec![0.0f32; batch * channels_in * height * width];

        for b in 0..batch {
            for co in 0..channels_out {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let grad_val = grad_output_data
                            [b * (channels_out * out_h * out_w) + co * (out_h * out_w) + oh * out_w + ow];

                        for ci in 0..channels_in {
                            for fh in 0..kh {
                                for fw in 0..kw {
                                    let ih = (oh * stride.0 + fh) as isize - padding.0 as isize;
                                    let iw = (ow * stride.1 + fw) as isize - padding.1 as isize;

                                    if ih >= 0
                                        && ih < height as isize
                                        && iw >= 0
                                        && iw < width as isize
                                    {
                                        let input_idx = b * (channels_in * height * width)
                                            + ci * (height * width)
                                            + (ih as usize) * width
                                            + iw as usize;
                                        let kernel_idx = co * (channels_in * kh * kw)
                                            + ci * (kh * kw)
                                            + fh * kw
                                            + fw;
                                        input_grad[input_idx] += grad_val * kernel_data[kernel_idx];
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Compute kernel gradient
        let mut kernel_grad = vec![0.0f32; channels_out * channels_in * kh * kw];

        for b in 0..batch {
            for co in 0..channels_out {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let grad_val = grad_output_data
                            [b * (channels_out * out_h * out_w) + co * (out_h * out_w) + oh * out_w + ow];

                        for ci in 0..channels_in {
                            for fh in 0..kh {
                                for fw in 0..kw {
                                    let ih = (oh * stride.0 + fh) as isize - padding.0 as isize;
                                    let iw = (ow * stride.1 + fw) as isize - padding.1 as isize;

                                    if ih >= 0
                                        && ih < height as isize
                                        && iw >= 0
                                        && iw < width as isize
                                    {
                                        let input_idx = b * (channels_in * height * width)
                                            + ci * (height * width)
                                            + (ih as usize) * width
                                            + iw as usize;
                                        let kernel_idx = co * (channels_in * kh * kw)
                                            + ci * (kh * kw)
                                            + fh * kw
                                            + fw;
                                        kernel_grad[kernel_idx] += grad_val * input_data[input_idx];
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let input_grad_tensor = Tensor::new_f32(
            input_grad,
            vec![batch, channels_in, height, width],
            self.device,
        )?;
        let kernel_grad_tensor = Tensor::new_f32(
            kernel_grad,
            vec![channels_out, channels_in, kh, kw],
            self.device,
        )?;

        Ok((input_grad_tensor, kernel_grad_tensor))
    }

    // ─── Autograd ───────────────────────────────────────────────────────

    /// Perform reverse-mode automatic differentiation (backward pass).
    ///
    /// Computes gradients for this tensor by propagating a gradient of 1.0
    /// backward through the computation graph. The gradient is stored in the
    /// `grad` field.
    ///
    /// This is a simplified tape-based approach: for tensors that require grad,
    /// calling backward() initializes the gradient to ones (dL/dL = 1) and
    /// stores it. For more complex graphs, operations should record their
    /// inputs and backward functions on a tape.
    ///
    /// # Errors
    /// Returns `PhiMlError::Runtime` if the tensor does not require grad.
    pub fn backward(&mut self) -> Result<(), PhiMlError> {
        if !self.requires_grad {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::backward".to_string(),
                cause: "cannot call backward on a tensor that does not require grad".to_string(),
            });
        }

        // Initialize gradient as ones (dL/dL = 1.0) for the output tensor
        let numel = self.numel();
        let ones = vec![1.0f32; numel];
        let grad_tensor = Tensor::new_f32(ones, self.shape.clone(), self.device)?;
        self.grad = Some(Box::new(grad_tensor));

        Ok(())
    }

    /// Set the gradient tensor directly.
    ///
    /// This is useful for manually providing upstream gradients when
    /// implementing custom backward passes.
    pub fn set_grad(&mut self, grad: Tensor) -> Result<(), PhiMlError> {
        if grad.shape != self.shape {
            return Err(PhiMlError::Runtime {
                operation: "Tensor::set_grad".to_string(),
                cause: format!(
                    "gradient shape {:?} does not match tensor shape {:?}",
                    grad.shape, self.shape
                ),
            });
        }
        self.grad = Some(Box::new(grad));
        Ok(())
    }

    /// Zero out the gradient (useful before a new backward pass).
    pub fn zero_grad(&mut self) {
        self.grad = None;
    }

    // ─── Private Helpers ────────────────────────────────────────────────

    /// Get data as f32 values (converting from f16 if needed).
    fn get_f32_data(&self) -> Result<Vec<f32>, PhiMlError> {
        match self.dtype {
            DType::F32 => Ok(self.to_f32_vec()),
            DType::F16 => Ok(self.to_f16_as_f32_vec()),
        }
    }

    /// Apply a binary element-wise operation.
    fn binary_op(
        &self,
        other: &Tensor,
        op_name: &str,
        f: impl Fn(f32, f32) -> f32,
    ) -> Result<Tensor, PhiMlError> {
        if self.shape != other.shape {
            return Err(PhiMlError::Runtime {
                operation: format!("Tensor::{}", op_name),
                cause: format!(
                    "shape mismatch: {:?} vs {:?}",
                    self.shape, other.shape
                ),
            });
        }

        let a = self.get_f32_data()?;
        let b = other.get_f32_data()?;
        let result: Vec<f32> = a.iter().zip(b.iter()).map(|(&x, &y)| f(x, y)).collect();

        // Output in the same dtype as self
        match self.dtype {
            DType::F32 => Tensor::new_f32(result, self.shape.clone(), self.device),
            DType::F16 => {
                let f16_data: Vec<u16> = result.iter().map(|v| f16::from_f32(*v).to_bits()).collect();
                Tensor::new_f16(f16_data, self.shape.clone(), self.device)
            }
        }
    }

    /// Apply a unary element-wise operation.
    fn unary_op(
        &self,
        op_name: &str,
        f: impl Fn(f32) -> f32,
    ) -> Result<Tensor, PhiMlError> {
        let _ = op_name; // used for error context if needed
        let data = self.get_f32_data()?;
        let result: Vec<f32> = data.iter().map(|&x| f(x)).collect();

        match self.dtype {
            DType::F32 => Tensor::new_f32(result, self.shape.clone(), self.device),
            DType::F16 => {
                let f16_data: Vec<u16> = result.iter().map(|v| f16::from_f32(*v).to_bits()).collect();
                Tensor::new_f16(f16_data, self.shape.clone(), self.device)
            }
        }
    }

    /// Apply an in-place binary operation.
    fn inplace_binary_op(
        &mut self,
        other: &Tensor,
        op_name: &str,
        f: impl Fn(f32, f32) -> f32,
    ) -> Result<(), PhiMlError> {
        if self.shape != other.shape {
            return Err(PhiMlError::Runtime {
                operation: format!("Tensor::{}", op_name),
                cause: format!(
                    "shape mismatch: {:?} vs {:?}",
                    self.shape, other.shape
                ),
            });
        }

        let a = self.get_f32_data()?;
        let b = other.get_f32_data()?;
        let result: Vec<f32> = a.iter().zip(b.iter()).map(|(&x, &y)| f(x, y)).collect();

        match self.dtype {
            DType::F32 => {
                self.data = result.iter().flat_map(|v| v.to_le_bytes()).collect();
            }
            DType::F16 => {
                self.data = result
                    .iter()
                    .map(|v| f16::from_f32(*v))
                    .flat_map(|v| v.to_le_bytes())
                    .collect();
            }
        }
        Ok(())
    }

    /// Apply a reduction operation along an axis.
    fn reduce_op(
        &self,
        axis: Option<usize>,
        op_name: &str,
        f: impl Fn(&[f32]) -> f32,
    ) -> Result<Tensor, PhiMlError> {
        let data = self.get_f32_data()?;

        match axis {
            None => {
                // Reduce all elements to a scalar
                let result = f(&data);
                Tensor::new_f32(vec![result], vec![1], self.device)
            }
            Some(ax) => {
                if ax >= self.ndim() {
                    return Err(PhiMlError::Runtime {
                        operation: format!("Tensor::{}", op_name),
                        cause: format!(
                            "axis {} out of range for tensor with {} dimensions",
                            ax, self.ndim()
                        ),
                    });
                }

                // Compute output shape (remove the reduced axis)
                let mut out_shape: Vec<usize> = self.shape.clone();
                out_shape.remove(ax);
                if out_shape.is_empty() {
                    out_shape.push(1);
                }

                let out_numel: usize = out_shape.iter().product();
                let axis_size = self.shape[ax];
                let mut result = Vec::with_capacity(out_numel);

                // For each position in the output, gather values along the axis
                let out_strides = compute_strides(&out_shape);
                for out_idx in 0..out_numel {
                    // Convert out_idx to coordinates in output
                    let mut remaining = out_idx;
                    let mut out_coords = vec![0usize; out_shape.len()];
                    for d in 0..out_shape.len() {
                        out_coords[d] = remaining / out_strides[d];
                        remaining %= out_strides[d];
                    }

                    // Map output coords to input coords (insert axis dimension)
                    let mut in_coords = Vec::with_capacity(self.ndim());
                    for d in 0..self.ndim() {
                        if d == ax {
                            in_coords.push(0); // placeholder
                        } else {
                            let out_d = if d < ax { d } else { d - 1 };
                            in_coords.push(out_coords[out_d]);
                        }
                    }

                    // Gather values along the axis
                    let mut values = Vec::with_capacity(axis_size);
                    for k in 0..axis_size {
                        in_coords[ax] = k;
                        let flat_idx: usize = in_coords
                            .iter()
                            .zip(self.strides.iter())
                            .map(|(c, s)| c * s)
                            .sum();
                        values.push(data[flat_idx]);
                    }

                    result.push(f(&values));
                }

                Tensor::new_f32(result, out_shape, self.device)
            }
        }
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Compute row-major (C-contiguous) strides from a shape.
///
/// For shape [2, 3, 4], strides are [12, 4, 1] (in elements).
fn compute_strides(shape: &[usize]) -> Vec<usize> {
    if shape.is_empty() {
        return vec![];
    }
    let mut strides = vec![1usize; shape.len()];
    for i in (0..shape.len() - 1).rev() {
        strides[i] = strides[i + 1] * shape[i + 1];
    }
    strides
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_f32_valid() {
        let t = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3], ComputeDevice::Cpu).unwrap();
        assert_eq!(t.shape(), &[2, 3]);
        assert_eq!(t.strides(), &[3, 1]);
        assert_eq!(t.dtype(), DType::F32);
        assert_eq!(t.numel(), 6);
        assert_eq!(t.ndim(), 2);
    }

    #[test]
    fn test_new_f32_shape_mismatch() {
        let result = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![2, 3], ComputeDevice::Cpu);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_f16_valid() {
        let data: Vec<u16> = vec![
            f16::from_f32(1.0).to_bits(),
            f16::from_f32(2.0).to_bits(),
            f16::from_f32(3.0).to_bits(),
            f16::from_f32(4.0).to_bits(),
        ];
        let t = Tensor::new_f16(data, vec![2, 2], ComputeDevice::Cpu).unwrap();
        assert_eq!(t.shape(), &[2, 2]);
        assert_eq!(t.dtype(), DType::F16);
        assert_eq!(t.numel(), 4);
    }

    #[test]
    fn test_element_wise_add() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![4.0, 5.0, 6.0], vec![3], ComputeDevice::Cpu).unwrap();
        let c = a.add(&b).unwrap();
        assert_eq!(c.to_f32_vec(), vec![5.0, 7.0, 9.0]);
    }

    #[test]
    fn test_element_wise_sub() {
        let a = Tensor::new_f32(vec![5.0, 7.0, 9.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        let c = a.sub(&b).unwrap();
        assert_eq!(c.to_f32_vec(), vec![4.0, 5.0, 6.0]);
    }

    #[test]
    fn test_element_wise_mul() {
        let a = Tensor::new_f32(vec![2.0, 3.0, 4.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![3.0, 4.0, 5.0], vec![3], ComputeDevice::Cpu).unwrap();
        let c = a.mul(&b).unwrap();
        assert_eq!(c.to_f32_vec(), vec![6.0, 12.0, 20.0]);
    }

    #[test]
    fn test_element_wise_div() {
        let a = Tensor::new_f32(vec![6.0, 12.0, 20.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![2.0, 3.0, 4.0], vec![3], ComputeDevice::Cpu).unwrap();
        let c = a.div(&b).unwrap();
        assert_eq!(c.to_f32_vec(), vec![3.0, 4.0, 5.0]);
    }

    #[test]
    fn test_shape_mismatch_error() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![1.0, 2.0], vec![2], ComputeDevice::Cpu).unwrap();
        let result = a.add(&b);
        assert!(result.is_err());
    }

    #[test]
    fn test_matmul_2x2() {
        // [[1, 2], [3, 4]] x [[5, 6], [7, 8]] = [[19, 22], [43, 50]]
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![5.0, 6.0, 7.0, 8.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let c = a.matmul(&b).unwrap();
        assert_eq!(c.shape(), &[2, 2]);
        assert_eq!(c.to_f32_vec(), vec![19.0, 22.0, 43.0, 50.0]);
    }

    #[test]
    fn test_matmul_shape_mismatch() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let result = a.matmul(&b);
        assert!(result.is_err());
    }

    #[test]
    fn test_transpose_2d() {
        // [[1, 2, 3], [4, 5, 6]] -> [[1, 4], [2, 5], [3, 6]]
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3], ComputeDevice::Cpu).unwrap();
        let t = a.transpose(0, 1).unwrap();
        assert_eq!(t.shape(), &[3, 2]);
        assert_eq!(t.to_f32_vec(), vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
    }

    #[test]
    fn test_reshape() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3], ComputeDevice::Cpu).unwrap();
        let b = a.reshape(vec![3, 2]).unwrap();
        assert_eq!(b.shape(), &[3, 2]);
        assert_eq!(b.to_f32_vec(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn test_reshape_invalid() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3], ComputeDevice::Cpu).unwrap();
        let result = a.reshape(vec![2, 2]);
        assert!(result.is_err());
    }

    #[test]
    fn test_sum_all() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let s = a.sum(None).unwrap();
        assert_eq!(s.to_f32_vec(), vec![10.0]);
    }

    #[test]
    fn test_sum_axis_0() {
        // [[1, 2], [3, 4]] -> sum along axis 0 -> [4, 6]
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let s = a.sum(Some(0)).unwrap();
        assert_eq!(s.shape(), &[2]);
        assert_eq!(s.to_f32_vec(), vec![4.0, 6.0]);
    }

    #[test]
    fn test_sum_axis_1() {
        // [[1, 2], [3, 4]] -> sum along axis 1 -> [3, 7]
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let s = a.sum(Some(1)).unwrap();
        assert_eq!(s.shape(), &[2]);
        assert_eq!(s.to_f32_vec(), vec![3.0, 7.0]);
    }

    #[test]
    fn test_mean_all() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let m = a.mean(None).unwrap();
        assert_eq!(m.to_f32_vec(), vec![2.5]);
    }

    #[test]
    fn test_max_min() {
        let a = Tensor::new_f32(vec![3.0, 1.0, 4.0, 1.0, 5.0, 9.0], vec![6], ComputeDevice::Cpu).unwrap();
        let mx = a.max(None).unwrap();
        let mn = a.min(None).unwrap();
        assert_eq!(mx.to_f32_vec(), vec![9.0]);
        assert_eq!(mn.to_f32_vec(), vec![1.0]);
    }

    #[test]
    fn test_inplace_add() {
        let mut a = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![10.0, 20.0, 30.0], vec![3], ComputeDevice::Cpu).unwrap();
        a.add_inplace(&b).unwrap();
        assert_eq!(a.to_f32_vec(), vec![11.0, 22.0, 33.0]);
    }

    #[test]
    fn test_inplace_mul() {
        let mut a = Tensor::new_f32(vec![2.0, 3.0, 4.0], vec![3], ComputeDevice::Cpu).unwrap();
        let b = Tensor::new_f32(vec![5.0, 6.0, 7.0], vec![3], ComputeDevice::Cpu).unwrap();
        a.mul_inplace(&b).unwrap();
        assert_eq!(a.to_f32_vec(), vec![10.0, 18.0, 28.0]);
    }

    #[test]
    fn test_scale_inplace() {
        let mut a = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        a.scale_inplace(2.0).unwrap();
        assert_eq!(a.to_f32_vec(), vec![2.0, 4.0, 6.0]);
    }

    #[test]
    fn test_exp_log_sqrt() {
        let a = Tensor::new_f32(vec![1.0, 4.0, 9.0], vec![3], ComputeDevice::Cpu).unwrap();
        let s = a.sqrt().unwrap();
        assert_eq!(s.to_f32_vec(), vec![1.0, 2.0, 3.0]);

        let b = Tensor::new_f32(vec![0.0, 1.0, 2.0], vec![3], ComputeDevice::Cpu).unwrap();
        let e = b.exp().unwrap();
        let expected: Vec<f32> = vec![0.0f32.exp(), 1.0f32.exp(), 2.0f32.exp()];
        assert_eq!(e.to_f32_vec(), expected);

        let c = Tensor::new_f32(vec![1.0, std::f32::consts::E, std::f32::consts::E * std::f32::consts::E], vec![3], ComputeDevice::Cpu).unwrap();
        let l = c.log().unwrap();
        let log_vals = l.to_f32_vec();
        assert!((log_vals[0] - 0.0).abs() < 1e-6);
        assert!((log_vals[1] - 1.0).abs() < 1e-6);
        assert!((log_vals[2] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_broadcast_to() {
        // [1, 2, 3] shape [3] -> broadcast to [2, 3]
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![1, 3], ComputeDevice::Cpu).unwrap();
        let b = a.broadcast_to(&[2, 3]).unwrap();
        assert_eq!(b.shape(), &[2, 3]);
        assert_eq!(b.to_f32_vec(), vec![1.0, 2.0, 3.0, 1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_strides_computation() {
        assert_eq!(compute_strides(&[2, 3, 4]), vec![12, 4, 1]);
        assert_eq!(compute_strides(&[5]), vec![1]);
        assert_eq!(compute_strides(&[2, 3]), vec![3, 1]);
    }

    #[test]
    fn test_dtype_element_size() {
        assert_eq!(DType::F32.element_size(), 4);
        assert_eq!(DType::F16.element_size(), 2);
    }

    #[test]
    fn test_f16_roundtrip() {
        let values = vec![1.0f32, 2.5, -3.0, 0.0];
        let f16_data: Vec<u16> = values.iter().map(|v| f16::from_f32(*v).to_bits()).collect();
        let t = Tensor::new_f16(f16_data, vec![4], ComputeDevice::Cpu).unwrap();
        let back = t.to_f16_as_f32_vec();
        for (a, b) in values.iter().zip(back.iter()) {
            assert!((a - b).abs() < 0.01, "f16 roundtrip failed: {} vs {}", a, b);
        }
    }

    #[test]
    fn test_double_transpose_involution() {
        let a = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![2, 3], ComputeDevice::Cpu).unwrap();
        let t1 = a.transpose(0, 1).unwrap();
        let t2 = t1.transpose(0, 1).unwrap();
        assert_eq!(t2.shape(), a.shape());
        assert_eq!(t2.to_f32_vec(), a.to_f32_vec());
    }

    // ─── Conv2d Tests ───────────────────────────────────────────────────

    #[test]
    fn test_conv2d_identity_kernel() {
        // Input: 1 batch, 1 channel, 3x3
        // Kernel: 1 output channel, 1 input channel, 1x1 with value 1.0
        // Expected: output == input (identity convolution)
        let input_data = vec![
            1.0, 2.0, 3.0,
            4.0, 5.0, 6.0,
            7.0, 8.0, 9.0,
        ];
        let input = Tensor::new_f32(input_data.clone(), vec![1, 1, 3, 3], ComputeDevice::Cpu).unwrap();
        let kernel = Tensor::new_f32(vec![1.0], vec![1, 1, 1, 1], ComputeDevice::Cpu).unwrap();

        let output = input.conv2d(&kernel, (1, 1), (0, 0)).unwrap();
        assert_eq!(output.shape(), &[1, 1, 3, 3]);
        assert_eq!(output.to_f32_vec(), input_data);
    }

    #[test]
    fn test_conv2d_3x3_kernel_no_padding() {
        // Input: 1 batch, 1 channel, 4x4
        // Kernel: 1 output channel, 1 input channel, 3x3 (all ones)
        // Stride: (1, 1), Padding: (0, 0)
        // Output: 1 batch, 1 channel, 2x2
        let input = Tensor::new_f32(
            vec![
                1.0, 2.0, 3.0, 4.0,
                5.0, 6.0, 7.0, 8.0,
                9.0, 10.0, 11.0, 12.0,
                13.0, 14.0, 15.0, 16.0,
            ],
            vec![1, 1, 4, 4],
            ComputeDevice::Cpu,
        ).unwrap();
        let kernel = Tensor::new_f32(vec![1.0; 9], vec![1, 1, 3, 3], ComputeDevice::Cpu).unwrap();

        let output = input.conv2d(&kernel, (1, 1), (0, 0)).unwrap();
        assert_eq!(output.shape(), &[1, 1, 2, 2]);

        // Top-left: sum of 1+2+3+5+6+7+9+10+11 = 54
        // Top-right: sum of 2+3+4+6+7+8+10+11+12 = 63
        // Bottom-left: sum of 5+6+7+9+10+11+13+14+15 = 90
        // Bottom-right: sum of 6+7+8+10+11+12+14+15+16 = 99
        assert_eq!(output.to_f32_vec(), vec![54.0, 63.0, 90.0, 99.0]);
    }

    #[test]
    fn test_conv2d_with_padding() {
        // Input: 1 batch, 1 channel, 3x3
        // Kernel: 1 output channel, 1 input channel, 3x3 (all ones)
        // Stride: (1, 1), Padding: (1, 1)
        // Output: 1 batch, 1 channel, 3x3 (same size due to padding)
        let input = Tensor::new_f32(
            vec![
                1.0, 2.0, 3.0,
                4.0, 5.0, 6.0,
                7.0, 8.0, 9.0,
            ],
            vec![1, 1, 3, 3],
            ComputeDevice::Cpu,
        ).unwrap();
        let kernel = Tensor::new_f32(vec![1.0; 9], vec![1, 1, 3, 3], ComputeDevice::Cpu).unwrap();

        let output = input.conv2d(&kernel, (1, 1), (1, 1)).unwrap();
        assert_eq!(output.shape(), &[1, 1, 3, 3]);

        // With padding=1, the padded input is 5x5 (zeros around the 3x3 input)
        // Top-left output: 0+0+0 + 0+1+2 + 0+4+5 = 12
        // Top-center: 0+0+0 + 1+2+3 + 4+5+6 = 21
        // Top-right: 0+0+0 + 2+3+0 + 5+6+0 = 16
        // Mid-left: 0+1+2 + 0+4+5 + 0+7+8 = 27
        // Center: 1+2+3 + 4+5+6 + 7+8+9 = 45
        // Mid-right: 2+3+0 + 5+6+0 + 8+9+0 = 33
        // Bot-left: 0+4+5 + 0+7+8 + 0+0+0 = 24
        // Bot-center: 4+5+6 + 7+8+9 + 0+0+0 = 39
        // Bot-right: 5+6+0 + 8+9+0 + 0+0+0 = 28
        assert_eq!(output.to_f32_vec(), vec![12.0, 21.0, 16.0, 27.0, 45.0, 33.0, 24.0, 39.0, 28.0]);
    }

    #[test]
    fn test_conv2d_with_stride() {
        // Input: 1 batch, 1 channel, 4x4
        // Kernel: 1 output channel, 1 input channel, 2x2 (all ones)
        // Stride: (2, 2), Padding: (0, 0)
        // Output: 1 batch, 1 channel, 2x2
        let input = Tensor::new_f32(
            vec![
                1.0, 2.0, 3.0, 4.0,
                5.0, 6.0, 7.0, 8.0,
                9.0, 10.0, 11.0, 12.0,
                13.0, 14.0, 15.0, 16.0,
            ],
            vec![1, 1, 4, 4],
            ComputeDevice::Cpu,
        ).unwrap();
        let kernel = Tensor::new_f32(vec![1.0; 4], vec![1, 1, 2, 2], ComputeDevice::Cpu).unwrap();

        let output = input.conv2d(&kernel, (2, 2), (0, 0)).unwrap();
        assert_eq!(output.shape(), &[1, 1, 2, 2]);

        // (0,0): 1+2+5+6 = 14
        // (0,1): 3+4+7+8 = 22
        // (1,0): 9+10+13+14 = 46
        // (1,1): 11+12+15+16 = 54
        assert_eq!(output.to_f32_vec(), vec![14.0, 22.0, 46.0, 54.0]);
    }

    #[test]
    fn test_conv2d_multiple_channels() {
        // Input: 1 batch, 2 channels, 3x3
        // Kernel: 1 output channel, 2 input channels, 2x2
        // Stride: (1, 1), Padding: (0, 0)
        // Output: 1 batch, 1 channel, 2x2
        let input = Tensor::new_f32(
            vec![
                // Channel 0
                1.0, 2.0, 3.0,
                4.0, 5.0, 6.0,
                7.0, 8.0, 9.0,
                // Channel 1
                9.0, 8.0, 7.0,
                6.0, 5.0, 4.0,
                3.0, 2.0, 1.0,
            ],
            vec![1, 2, 3, 3],
            ComputeDevice::Cpu,
        ).unwrap();
        // Kernel: channel 0 weights = [1,0,0,0], channel 1 weights = [0,0,0,1]
        let kernel = Tensor::new_f32(
            vec![
                1.0, 0.0, 0.0, 0.0,  // filter for input channel 0
                0.0, 0.0, 0.0, 1.0,  // filter for input channel 1
            ],
            vec![1, 2, 2, 2],
            ComputeDevice::Cpu,
        ).unwrap();

        let output = input.conv2d(&kernel, (1, 1), (0, 0)).unwrap();
        assert_eq!(output.shape(), &[1, 1, 2, 2]);

        // (0,0): ch0[0,0]*1 + ch1[1,1]*1 = 1 + 5 = 6
        // (0,1): ch0[0,1]*1 + ch1[1,2]*1 = 2 + 4 = 6
        // (1,0): ch0[1,0]*1 + ch1[2,1]*1 = 4 + 2 = 6
        // (1,1): ch0[1,1]*1 + ch1[2,2]*1 = 5 + 1 = 6
        assert_eq!(output.to_f32_vec(), vec![6.0, 6.0, 6.0, 6.0]);
    }

    #[test]
    fn test_conv2d_multiple_output_channels() {
        // Input: 1 batch, 1 channel, 3x3
        // Kernel: 2 output channels, 1 input channel, 2x2
        // Output: 1 batch, 2 channels, 2x2
        let input = Tensor::new_f32(
            vec![
                1.0, 2.0, 3.0,
                4.0, 5.0, 6.0,
                7.0, 8.0, 9.0,
            ],
            vec![1, 1, 3, 3],
            ComputeDevice::Cpu,
        ).unwrap();
        let kernel = Tensor::new_f32(
            vec![
                1.0, 1.0, 1.0, 1.0,  // output channel 0: all ones
                -1.0, -1.0, -1.0, -1.0,  // output channel 1: all negative ones
            ],
            vec![2, 1, 2, 2],
            ComputeDevice::Cpu,
        ).unwrap();

        let output = input.conv2d(&kernel, (1, 1), (0, 0)).unwrap();
        assert_eq!(output.shape(), &[1, 2, 2, 2]);

        let data = output.to_f32_vec();
        // Output channel 0: sums of 2x2 windows
        assert_eq!(data[0], 12.0); // 1+2+4+5
        assert_eq!(data[1], 16.0); // 2+3+5+6
        assert_eq!(data[2], 24.0); // 4+5+7+8
        assert_eq!(data[3], 28.0); // 5+6+8+9
        // Output channel 1: negative sums
        assert_eq!(data[4], -12.0);
        assert_eq!(data[5], -16.0);
        assert_eq!(data[6], -24.0);
        assert_eq!(data[7], -28.0);
    }

    #[test]
    fn test_conv2d_shape_mismatch_error() {
        // Input has 2 channels but kernel expects 3
        let input = Tensor::new_f32(vec![0.0; 18], vec![1, 2, 3, 3], ComputeDevice::Cpu).unwrap();
        let kernel = Tensor::new_f32(vec![0.0; 27], vec![1, 3, 3, 3], ComputeDevice::Cpu).unwrap();
        let result = input.conv2d(&kernel, (1, 1), (0, 0));
        assert!(result.is_err());
    }

    #[test]
    fn test_conv2d_wrong_ndim_error() {
        // 2D input instead of 4D
        let input = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        let kernel = Tensor::new_f32(vec![1.0], vec![1, 1, 1, 1], ComputeDevice::Cpu).unwrap();
        let result = input.conv2d(&kernel, (1, 1), (0, 0));
        assert!(result.is_err());
    }

    // ─── Conv2d Backward Tests ──────────────────────────────────────────

    #[test]
    fn test_conv2d_backward_kernel_grad() {
        // Input: 1 batch, 1 channel, 3x3
        // Kernel: 1 output channel, 1 input channel, 2x2
        // grad_output: all ones (1 batch, 1 channel, 2x2)
        let input = Tensor::new_f32(
            vec![
                1.0, 2.0, 3.0,
                4.0, 5.0, 6.0,
                7.0, 8.0, 9.0,
            ],
            vec![1, 1, 3, 3],
            ComputeDevice::Cpu,
        ).unwrap();
        let kernel = Tensor::new_f32(vec![1.0; 4], vec![1, 1, 2, 2], ComputeDevice::Cpu).unwrap();
        let grad_output = Tensor::new_f32(vec![1.0; 4], vec![1, 1, 2, 2], ComputeDevice::Cpu).unwrap();

        let (input_grad, kernel_grad) = input.conv2d_backward(&grad_output, &kernel, (1, 1), (0, 0)).unwrap();

        assert_eq!(input_grad.shape(), &[1, 1, 3, 3]);
        assert_eq!(kernel_grad.shape(), &[1, 1, 2, 2]);

        // Kernel grad: each kernel weight's gradient is the sum of input patches
        // weighted by grad_output (all ones here)
        // kg[0,0] = input[0,0] + input[0,1] + input[1,0] + input[1,1] = 1+2+4+5 = 12
        // kg[0,1] = input[0,1] + input[0,2] + input[1,1] + input[1,2] = 2+3+5+6 = 16
        // kg[1,0] = input[1,0] + input[1,1] + input[2,0] + input[2,1] = 4+5+7+8 = 24
        // kg[1,1] = input[1,1] + input[1,2] + input[2,1] + input[2,2] = 5+6+8+9 = 28
        assert_eq!(kernel_grad.to_f32_vec(), vec![12.0, 16.0, 24.0, 28.0]);
    }

    #[test]
    fn test_conv2d_backward_input_grad() {
        // Input: 1 batch, 1 channel, 3x3
        // Kernel: 1 output channel, 1 input channel, 2x2 with values [1,2,3,4]
        // grad_output: all ones (1 batch, 1 channel, 2x2)
        let input = Tensor::new_f32(vec![0.0; 9], vec![1, 1, 3, 3], ComputeDevice::Cpu).unwrap();
        let kernel = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![1, 1, 2, 2], ComputeDevice::Cpu).unwrap();
        let grad_output = Tensor::new_f32(vec![1.0; 4], vec![1, 1, 2, 2], ComputeDevice::Cpu).unwrap();

        let (input_grad, _) = input.conv2d_backward(&grad_output, &kernel, (1, 1), (0, 0)).unwrap();

        assert_eq!(input_grad.shape(), &[1, 1, 3, 3]);

        // Input grad computation:
        // Each input position accumulates kernel weight * grad_output for each output position it contributes to
        // Position (0,0): contributes to output (0,0) via kernel[0,0]=1 → grad = 1*1 = 1
        // Position (0,1): contributes to output (0,0) via kernel[0,1]=2, output (0,1) via kernel[0,0]=1 → grad = 2+1 = 3
        // Position (0,2): contributes to output (0,1) via kernel[0,1]=2 → grad = 2
        // Position (1,0): contributes to output (0,0) via kernel[1,0]=3, output (1,0) via kernel[0,0]=1 → grad = 3+1 = 4
        // Position (1,1): contributes to output (0,0) via kernel[1,1]=4, (0,1) via kernel[1,0]=3, (1,0) via kernel[0,1]=2, (1,1) via kernel[0,0]=1 → grad = 4+3+2+1 = 10
        // Position (1,2): contributes to output (0,1) via kernel[1,1]=4, (1,1) via kernel[0,1]=2 → grad = 4+2 = 6
        // Position (2,0): contributes to output (1,0) via kernel[1,0]=3 → grad = 3
        // Position (2,1): contributes to output (1,0) via kernel[1,1]=4, (1,1) via kernel[1,0]=3 → grad = 4+3 = 7
        // Position (2,2): contributes to output (1,1) via kernel[1,1]=4 → grad = 4
        assert_eq!(input_grad.to_f32_vec(), vec![1.0, 3.0, 2.0, 4.0, 10.0, 6.0, 3.0, 7.0, 4.0]);
    }

    // ─── Autograd Tests ─────────────────────────────────────────────────

    #[test]
    fn test_backward_initializes_grad() {
        let mut t = Tensor::new_f32(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2], ComputeDevice::Cpu).unwrap();
        t.set_requires_grad(true);

        t.backward().unwrap();

        let grad = t.grad().unwrap();
        assert_eq!(grad.shape(), &[2, 2]);
        assert_eq!(grad.to_f32_vec(), vec![1.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn test_backward_requires_grad_error() {
        let mut t = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        // requires_grad is false by default
        let result = t.backward();
        assert!(result.is_err());
    }

    #[test]
    fn test_set_grad() {
        let mut t = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        let grad = Tensor::new_f32(vec![0.1, 0.2, 0.3], vec![3], ComputeDevice::Cpu).unwrap();
        t.set_grad(grad).unwrap();

        let g = t.grad().unwrap();
        assert_eq!(g.to_f32_vec(), vec![0.1, 0.2, 0.3]);
    }

    #[test]
    fn test_set_grad_shape_mismatch() {
        let mut t = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        let grad = Tensor::new_f32(vec![0.1, 0.2], vec![2], ComputeDevice::Cpu).unwrap();
        let result = t.set_grad(grad);
        assert!(result.is_err());
    }

    #[test]
    fn test_zero_grad() {
        let mut t = Tensor::new_f32(vec![1.0, 2.0, 3.0], vec![3], ComputeDevice::Cpu).unwrap();
        t.set_requires_grad(true);
        t.backward().unwrap();
        assert!(t.grad().is_some());

        t.zero_grad();
        assert!(t.grad().is_none());
    }

    #[test]
    fn test_conv2d_requires_grad_propagation() {
        let mut input = Tensor::new_f32(vec![1.0; 9], vec![1, 1, 3, 3], ComputeDevice::Cpu).unwrap();
        input.set_requires_grad(true);
        let kernel = Tensor::new_f32(vec![1.0; 4], vec![1, 1, 2, 2], ComputeDevice::Cpu).unwrap();

        let output = input.conv2d(&kernel, (1, 1), (0, 0)).unwrap();
        assert!(output.requires_grad());
    }
}
