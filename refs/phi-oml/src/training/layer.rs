//! Layer abstractions for the portable training graph.
//!
//! Provides layer types equivalent to MLCompute layers: fully-connected,
//! convolution (1D and 2D), batch normalization, layer normalization,
//! activation (ReLU, Tanh, Sigmoid), softmax, and dropout.

use crate::error::PhiMlError;
use crate::training::tensor::{check_nan_inf, Tensor};

/// Activation function types.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ActivationType {
    /// Rectified Linear Unit: max(0, x)
    ReLU,
    /// Hyperbolic tangent
    Tanh,
    /// Sigmoid: 1 / (1 + exp(-x))
    Sigmoid,
}

/// A neural network layer with a forward pass method.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Layer {
    /// Fully-connected (dense) layer.
    FullyConnected {
        /// Number of input features.
        in_features: usize,
        /// Number of output features.
        out_features: usize,
        /// Weight matrix of shape (in_features, out_features).
        weights: Tensor,
        /// Bias vector of shape (out_features,).
        bias: Tensor,
    },
    /// 1D convolution layer.
    Conv1d {
        /// Convolution kernel.
        kernel: Tensor,
        /// Bias tensor.
        bias: Tensor,
        /// Stride for the convolution.
        stride: usize,
    },
    /// 2D convolution layer.
    Conv2d {
        /// Convolution kernel.
        kernel: Tensor,
        /// Bias tensor.
        bias: Tensor,
        /// Stride (height, width) for the convolution.
        stride: (usize, usize),
    },
    /// Batch normalization layer.
    BatchNorm {
        /// Scale parameter (gamma).
        gamma: Tensor,
        /// Shift parameter (beta).
        beta: Tensor,
        /// Running mean for inference.
        running_mean: Vec<f32>,
        /// Running variance for inference.
        running_var: Vec<f32>,
    },
    /// Layer normalization.
    LayerNorm {
        /// Scale parameter (gamma).
        gamma: Tensor,
        /// Shift parameter (beta).
        beta: Tensor,
    },
    /// Activation function layer.
    Activation {
        /// The type of activation function.
        kind: ActivationType,
    },
    /// Softmax layer.
    Softmax {
        /// Dimension along which to compute softmax.
        dim: usize,
    },
    /// Dropout layer (training only).
    Dropout {
        /// Drop probability in [0.0, 1.0].
        rate: f32,
    },
}

impl Layer {
    /// Create a new fully-connected layer with zero-initialized weights and bias.
    pub fn fully_connected(in_features: usize, out_features: usize) -> Result<Self, PhiMlError> {
        let weights = Tensor::zeros(vec![in_features, out_features])?.with_grad();
        let bias = Tensor::zeros(vec![out_features])?.with_grad();
        Ok(Layer::FullyConnected {
            in_features,
            out_features,
            weights,
            bias,
        })
    }

    /// Create a new Conv1d layer.
    ///
    /// kernel shape: (out_channels, in_channels, kernel_size)
    pub fn conv1d(
        out_channels: usize,
        in_channels: usize,
        kernel_size: usize,
        stride: usize,
    ) -> Result<Self, PhiMlError> {
        let kernel = Tensor::zeros(vec![out_channels, in_channels, kernel_size])?.with_grad();
        let bias = Tensor::zeros(vec![out_channels])?.with_grad();
        Ok(Layer::Conv1d {
            kernel,
            bias,
            stride,
        })
    }

    /// Create a new Conv2d layer.
    ///
    /// kernel shape: (out_channels, in_channels, kernel_h, kernel_w)
    pub fn conv2d(
        out_channels: usize,
        in_channels: usize,
        kernel_h: usize,
        kernel_w: usize,
        stride: (usize, usize),
    ) -> Result<Self, PhiMlError> {
        let kernel =
            Tensor::zeros(vec![out_channels, in_channels, kernel_h, kernel_w])?.with_grad();
        let bias = Tensor::zeros(vec![out_channels])?.with_grad();
        Ok(Layer::Conv2d {
            kernel,
            bias,
            stride,
        })
    }

    /// Create a new BatchNorm layer for the given number of features.
    pub fn batch_norm(num_features: usize) -> Result<Self, PhiMlError> {
        let gamma = Tensor::ones(vec![num_features])?.with_grad();
        let beta = Tensor::zeros(vec![num_features])?.with_grad();
        Ok(Layer::BatchNorm {
            gamma,
            beta,
            running_mean: vec![0.0; num_features],
            running_var: vec![1.0; num_features],
        })
    }

    /// Create a new LayerNorm layer for the given number of features.
    pub fn layer_norm(num_features: usize) -> Result<Self, PhiMlError> {
        let gamma = Tensor::ones(vec![num_features])?.with_grad();
        let beta = Tensor::zeros(vec![num_features])?.with_grad();
        Ok(Layer::LayerNorm { gamma, beta })
    }

    /// Create a new activation layer.
    pub fn activation(kind: ActivationType) -> Self {
        Layer::Activation { kind }
    }

    /// Create a new softmax layer.
    pub fn softmax(dim: usize) -> Self {
        Layer::Softmax { dim }
    }

    /// Create a new dropout layer.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if rate is not in [0.0, 1.0].
    pub fn dropout(rate: f32) -> Result<Self, PhiMlError> {
        if !(0.0..=1.0).contains(&rate) {
            return Err(PhiMlError::Config {
                operation: "Layer::dropout".to_string(),
                message: format!("Dropout rate must be in [0.0, 1.0], got {}", rate),
            });
        }
        Ok(Layer::Dropout { rate })
    }

    /// Execute the forward pass for this layer.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if input shape is incompatible or NaN/Inf is produced.
    pub fn forward(&self, input: &Tensor) -> Result<Tensor, PhiMlError> {
        match self {
            Layer::FullyConnected {
                in_features,
                out_features,
                weights,
                bias,
            } => forward_fully_connected(input, *in_features, *out_features, weights, bias),
            Layer::Conv1d {
                kernel,
                bias,
                stride,
            } => forward_conv1d(input, kernel, bias, *stride),
            Layer::Conv2d {
                kernel,
                bias,
                stride,
            } => forward_conv2d(input, kernel, bias, *stride),
            Layer::BatchNorm {
                gamma,
                beta,
                running_mean,
                running_var,
            } => forward_batch_norm(input, gamma, beta, running_mean, running_var),
            Layer::LayerNorm { gamma, beta } => forward_layer_norm(input, gamma, beta),
            Layer::Activation { kind } => forward_activation(input, *kind),
            Layer::Softmax { dim } => forward_softmax(input, *dim),
            Layer::Dropout { rate } => forward_dropout(input, *rate),
        }
    }
}

/// Forward pass for fully-connected layer.
/// Input: [batch, in_features] or [in_features]
/// Output: [batch, out_features] or [out_features]
fn forward_fully_connected(
    input: &Tensor,
    in_features: usize,
    out_features: usize,
    weights: &Tensor,
    bias: &Tensor,
) -> Result<Tensor, PhiMlError> {
    let input_shape = input.shape();

    // Handle both batched [B, in] and unbatched [in] inputs
    let (batch_size, input_features) = match input_shape.len() {
        1 => (1, input_shape[0]),
        2 => (input_shape[0], input_shape[1]),
        _ => {
            return Err(PhiMlError::Runtime {
                operation: "FullyConnected::forward".to_string(),
                cause: format!("Expected 1D or 2D input, got shape {:?}", input_shape),
            });
        }
    };

    if input_features != in_features {
        return Err(PhiMlError::Runtime {
            operation: "FullyConnected::forward".to_string(),
            cause: format!(
                "Input features {} doesn't match layer in_features {}",
                input_features, in_features
            ),
        });
    }

    // output = input @ weights + bias
    let mut data = vec![0.0f32; batch_size * out_features];
    for b in 0..batch_size {
        for o in 0..out_features {
            let mut sum = bias.data()[o];
            for i in 0..in_features {
                sum += input.data()[b * in_features + i] * weights.data()[i * out_features + o];
            }
            data[b * out_features + o] = sum;
        }
    }

    check_nan_inf(&data, "FullyConnected::forward")?;

    let out_shape = if input_shape.len() == 1 {
        vec![out_features]
    } else {
        vec![batch_size, out_features]
    };

    Tensor::new(data, out_shape)
}

/// Forward pass for 1D convolution.
/// Input: [batch, in_channels, length] or [in_channels, length]
/// Kernel: [out_channels, in_channels, kernel_size]
fn forward_conv1d(
    input: &Tensor,
    kernel: &Tensor,
    bias: &Tensor,
    stride: usize,
) -> Result<Tensor, PhiMlError> {
    let input_shape = input.shape();
    let kernel_shape = kernel.shape();

    let (batch_size, in_channels, length) = match input_shape.len() {
        2 => (1, input_shape[0], input_shape[1]),
        3 => (input_shape[0], input_shape[1], input_shape[2]),
        _ => {
            return Err(PhiMlError::Runtime {
                operation: "Conv1d::forward".to_string(),
                cause: format!("Expected 2D or 3D input, got shape {:?}", input_shape),
            });
        }
    };

    let out_channels = kernel_shape[0];
    let _kernel_in_channels = kernel_shape[1];
    let kernel_size = kernel_shape[2];

    let out_length = (length - kernel_size) / stride + 1;
    let mut data = vec![0.0f32; batch_size * out_channels * out_length];

    for b in 0..batch_size {
        for oc in 0..out_channels {
            for ol in 0..out_length {
                let mut sum = bias.data()[oc];
                for ic in 0..in_channels {
                    for k in 0..kernel_size {
                        let input_idx = b * in_channels * length + ic * length + ol * stride + k;
                        let kernel_idx = oc * in_channels * kernel_size + ic * kernel_size + k;
                        sum += input.data()[input_idx] * kernel.data()[kernel_idx];
                    }
                }
                data[b * out_channels * out_length + oc * out_length + ol] = sum;
            }
        }
    }

    check_nan_inf(&data, "Conv1d::forward")?;

    let out_shape = if input_shape.len() == 2 {
        vec![out_channels, out_length]
    } else {
        vec![batch_size, out_channels, out_length]
    };

    Tensor::new(data, out_shape)
}

/// Forward pass for 2D convolution.
/// Input: [batch, in_channels, height, width] or [in_channels, height, width]
/// Kernel: [out_channels, in_channels, kernel_h, kernel_w]
fn forward_conv2d(
    input: &Tensor,
    kernel: &Tensor,
    bias: &Tensor,
    stride: (usize, usize),
) -> Result<Tensor, PhiMlError> {
    let input_shape = input.shape();
    let kernel_shape = kernel.shape();

    let (batch_size, in_channels, height, width) = match input_shape.len() {
        3 => (1, input_shape[0], input_shape[1], input_shape[2]),
        4 => (
            input_shape[0],
            input_shape[1],
            input_shape[2],
            input_shape[3],
        ),
        _ => {
            return Err(PhiMlError::Runtime {
                operation: "Conv2d::forward".to_string(),
                cause: format!("Expected 3D or 4D input, got shape {:?}", input_shape),
            });
        }
    };

    let out_channels = kernel_shape[0];
    let _kernel_in_channels = kernel_shape[1];
    let kernel_h = kernel_shape[2];
    let kernel_w = kernel_shape[3];

    let out_h = (height - kernel_h) / stride.0 + 1;
    let out_w = (width - kernel_w) / stride.1 + 1;
    let mut data = vec![0.0f32; batch_size * out_channels * out_h * out_w];

    for b in 0..batch_size {
        for oc in 0..out_channels {
            for oh in 0..out_h {
                for ow in 0..out_w {
                    let mut sum = bias.data()[oc];
                    for ic in 0..in_channels {
                        for kh in 0..kernel_h {
                            for kw in 0..kernel_w {
                                let ih = oh * stride.0 + kh;
                                let iw = ow * stride.1 + kw;
                                let input_idx = b * in_channels * height * width
                                    + ic * height * width
                                    + ih * width
                                    + iw;
                                let kernel_idx = oc * in_channels * kernel_h * kernel_w
                                    + ic * kernel_h * kernel_w
                                    + kh * kernel_w
                                    + kw;
                                sum += input.data()[input_idx] * kernel.data()[kernel_idx];
                            }
                        }
                    }
                    data[b * out_channels * out_h * out_w + oc * out_h * out_w + oh * out_w + ow] =
                        sum;
                }
            }
        }
    }

    check_nan_inf(&data, "Conv2d::forward")?;

    let out_shape = if input_shape.len() == 3 {
        vec![out_channels, out_h, out_w]
    } else {
        vec![batch_size, out_channels, out_h, out_w]
    };

    Tensor::new(data, out_shape)
}

/// Forward pass for batch normalization (inference mode).
/// Normalizes using running statistics: (x - mean) / sqrt(var + eps) * gamma + beta
fn forward_batch_norm(
    input: &Tensor,
    gamma: &Tensor,
    beta: &Tensor,
    running_mean: &[f32],
    running_var: &[f32],
) -> Result<Tensor, PhiMlError> {
    let eps = 1e-5f32;
    let mut data = input.data().to_vec();
    let num_features = running_mean.len();

    // Normalize each feature channel
    let elements_per_feature = data.len() / num_features;
    for f in 0..num_features {
        let mean = running_mean[f];
        let var = running_var[f];
        let std_inv = 1.0 / (var + eps).sqrt();
        let g = gamma.data()[f];
        let b = beta.data()[f];

        for i in 0..elements_per_feature {
            let idx = f * elements_per_feature + i;
            if idx < data.len() {
                data[idx] = (data[idx] - mean) * std_inv * g + b;
            }
        }
    }

    check_nan_inf(&data, "BatchNorm::forward")?;
    Tensor::new(data, input.shape().to_vec())
}

/// Forward pass for layer normalization.
/// Normalizes across the last dimension.
fn forward_layer_norm(input: &Tensor, gamma: &Tensor, beta: &Tensor) -> Result<Tensor, PhiMlError> {
    let eps = 1e-5f32;
    let shape = input.shape();
    let norm_size = *shape.last().unwrap_or(&1);
    let num_groups = input.numel() / norm_size;

    let mut data = input.data().to_vec();

    for g in 0..num_groups {
        let start = g * norm_size;
        let end = start + norm_size;
        let slice = &data[start..end];

        let mean: f32 = slice.iter().sum::<f32>() / norm_size as f32;
        let var: f32 =
            slice.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / norm_size as f32;
        let std_inv = 1.0 / (var + eps).sqrt();

        for i in 0..norm_size {
            let idx = start + i;
            data[idx] = (data[idx] - mean) * std_inv * gamma.data()[i] + beta.data()[i];
        }
    }

    check_nan_inf(&data, "LayerNorm::forward")?;
    Tensor::new(data, shape.to_vec())
}

/// Forward pass for activation functions.
fn forward_activation(input: &Tensor, kind: ActivationType) -> Result<Tensor, PhiMlError> {
    let data: Vec<f32> = match kind {
        ActivationType::ReLU => input.data().iter().map(|&x| x.max(0.0)).collect(),
        ActivationType::Tanh => input.data().iter().map(|&x| x.tanh()).collect(),
        ActivationType::Sigmoid => input
            .data()
            .iter()
            .map(|&x| 1.0 / (1.0 + (-x).exp()))
            .collect(),
    };

    check_nan_inf(&data, "Activation::forward")?;
    Tensor::new(data, input.shape().to_vec())
}

/// Forward pass for softmax along the specified dimension.
fn forward_softmax(input: &Tensor, dim: usize) -> Result<Tensor, PhiMlError> {
    let shape = input.shape();
    if dim >= shape.len() {
        return Err(PhiMlError::Runtime {
            operation: "Softmax::forward".to_string(),
            cause: format!("Softmax dim {} exceeds input rank {}", dim, shape.len()),
        });
    }

    // For simplicity, handle the common case of softmax over the last dimension
    let last_dim = *shape.last().unwrap();
    let num_groups = input.numel() / last_dim;
    let mut data = input.data().to_vec();

    if dim == shape.len() - 1 {
        for g in 0..num_groups {
            let start = g * last_dim;
            let end = start + last_dim;
            let slice = &data[start..end];

            let max_val = slice.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let exp_sum: f32 = slice.iter().map(|&x| (x - max_val).exp()).sum();

            for val in &mut data[start..end] {
                *val = (*val - max_val).exp() / exp_sum;
            }
        }
    } else {
        // General case: compute softmax along arbitrary dimension
        // For now, treat as identity for non-last dimensions (simplified)
        let dim_size = shape[dim];
        let outer_size: usize = shape[..dim].iter().product();
        let inner_size: usize = shape[dim + 1..].iter().product();

        for outer in 0..outer_size {
            for inner in 0..inner_size {
                // Gather values along the dim
                let mut max_val = f32::NEG_INFINITY;
                for d in 0..dim_size {
                    let idx = outer * dim_size * inner_size + d * inner_size + inner;
                    if data[idx] > max_val {
                        max_val = data[idx];
                    }
                }

                let mut exp_sum = 0.0f32;
                for d in 0..dim_size {
                    let idx = outer * dim_size * inner_size + d * inner_size + inner;
                    exp_sum += (data[idx] - max_val).exp();
                }

                for d in 0..dim_size {
                    let idx = outer * dim_size * inner_size + d * inner_size + inner;
                    data[idx] = (data[idx] - max_val).exp() / exp_sum;
                }
            }
        }
    }

    check_nan_inf(&data, "Softmax::forward")?;
    Tensor::new(data, shape.to_vec())
}

/// Forward pass for dropout (inference mode — no dropout applied).
/// During inference, dropout is a no-op (pass-through).
fn forward_dropout(input: &Tensor, _rate: f32) -> Result<Tensor, PhiMlError> {
    // In inference mode, dropout is identity
    Tensor::new(input.data().to_vec(), input.shape().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fully_connected_forward() {
        let mut layer = Layer::fully_connected(3, 2).unwrap();
        // Set weights to identity-like pattern
        if let Layer::FullyConnected {
            ref mut weights,
            ref mut bias,
            ..
        } = layer
        {
            // weights: [[1,0],[0,1],[0,0]] (3x2)
            weights.data_mut()[0] = 1.0;
            weights.data_mut()[3] = 1.0;
            // bias: [0.5, 0.5]
            bias.data_mut()[0] = 0.5;
            bias.data_mut()[1] = 0.5;
        }

        let input = Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap();
        let output = layer.forward(&input).unwrap();
        assert_eq!(output.shape(), &[2]);
        // output[0] = 1*1 + 2*0 + 3*0 + 0.5 = 1.5
        // output[1] = 1*0 + 2*1 + 3*0 + 0.5 = 2.5
        assert!((output.data()[0] - 1.5).abs() < 1e-6);
        assert!((output.data()[1] - 2.5).abs() < 1e-6);
    }

    #[test]
    fn test_fully_connected_batched() {
        let layer = Layer::fully_connected(2, 3).unwrap();
        let input = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]).unwrap();
        let output = layer.forward(&input).unwrap();
        assert_eq!(output.shape(), &[2, 3]);
    }

    #[test]
    fn test_activation_relu() {
        let layer = Layer::activation(ActivationType::ReLU);
        let input = Tensor::new(vec![-1.0, 0.0, 1.0, 2.0], vec![4]).unwrap();
        let output = layer.forward(&input).unwrap();
        assert_eq!(output.data(), &[0.0, 0.0, 1.0, 2.0]);
    }

    #[test]
    fn test_activation_sigmoid() {
        let layer = Layer::activation(ActivationType::Sigmoid);
        let input = Tensor::new(vec![0.0], vec![1]).unwrap();
        let output = layer.forward(&input).unwrap();
        assert!((output.data()[0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_softmax() {
        let layer = Layer::softmax(0);
        let input = Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap();
        let output = layer.forward(&input).unwrap();
        let sum: f32 = output.data().iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_dropout_inference() {
        let layer = Layer::dropout(0.5).unwrap();
        let input = Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap();
        let output = layer.forward(&input).unwrap();
        // In inference mode, dropout is identity
        assert_eq!(output.data(), input.data());
    }

    #[test]
    fn test_dropout_invalid_rate() {
        assert!(Layer::dropout(1.5).is_err());
        assert!(Layer::dropout(-0.1).is_err());
    }

    #[test]
    fn test_layer_norm() {
        let layer = Layer::layer_norm(3).unwrap();
        let input = Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap();
        let output = layer.forward(&input).unwrap();
        // After layer norm, mean should be ~0 and std ~1
        let mean: f32 = output.data().iter().sum::<f32>() / 3.0;
        assert!(mean.abs() < 1e-5);
    }

    #[test]
    fn test_conv1d_forward() {
        // Simple 1D convolution: 1 input channel, 1 output channel, kernel_size=2, stride=1
        let mut layer = Layer::conv1d(1, 1, 2, 1).unwrap();
        if let Layer::Conv1d {
            ref mut kernel,
            ref mut bias,
            ..
        } = layer
        {
            kernel.data_mut()[0] = 1.0;
            kernel.data_mut()[1] = 1.0;
            bias.data_mut()[0] = 0.0;
        }
        // Input: [1, 4] (1 channel, length 4)
        let input = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![1, 4]).unwrap();
        let output = layer.forward(&input).unwrap();
        // Output length = (4 - 2) / 1 + 1 = 3
        assert_eq!(output.shape(), &[1, 3]);
        assert_eq!(output.data(), &[3.0, 5.0, 7.0]);
    }
}
