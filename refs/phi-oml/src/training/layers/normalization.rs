//! MLCompute normalization layers: group normalization and instance normalization.
//!
//! Group normalization divides channels into groups and normalizes within each group.
//! Instance normalization is a special case where group_count equals channel_count.

use crate::error::PhiMlError;
use crate::training::tensor::check_nan_inf;

/// Group normalization layer that normalizes input tensors by dividing channels
/// into groups and normalizing within each group independently.
///
/// Input shape: `[batch, channels, height, width]`
/// Output shape: same as input
///
/// For each group, computes mean and variance across the spatial dimensions
/// and the channels within that group, then normalizes and applies an optional
/// affine transform (gamma * normalized + beta).
#[derive(Debug, Clone)]
pub struct MLCGroupNormalizationLayer {
    /// Number of groups to divide channels into.
    pub group_count: usize,
    /// Total number of channels (must be divisible by group_count).
    pub num_channels: usize,
    /// Small constant for numerical stability in division.
    pub epsilon: f64,
    /// Optional per-channel scale parameter (length = num_channels).
    pub gamma: Option<Vec<f64>>,
    /// Optional per-channel bias parameter (length = num_channels).
    pub beta: Option<Vec<f64>>,
}

impl MLCGroupNormalizationLayer {
    /// Create a new group normalization layer.
    ///
    /// # Arguments
    /// * `group_count` - Number of groups to divide channels into
    /// * `num_channels` - Total number of input channels
    /// * `epsilon` - Small constant for numerical stability (typically 1e-5)
    ///
    /// # Errors
    /// Returns `PhiMlError::Config` if `num_channels` is not divisible by `group_count`.
    pub fn new(
        group_count: usize,
        num_channels: usize,
        epsilon: f64,
    ) -> Result<Self, PhiMlError> {
        if group_count == 0 {
            return Err(PhiMlError::Config {
                operation: "MLCGroupNormalizationLayer::new".to_string(),
                message: "group_count must be greater than 0".to_string(),
            });
        }
        if num_channels == 0 {
            return Err(PhiMlError::Config {
                operation: "MLCGroupNormalizationLayer::new".to_string(),
                message: "num_channels must be greater than 0".to_string(),
            });
        }
        if num_channels % group_count != 0 {
            return Err(PhiMlError::Config {
                operation: "MLCGroupNormalizationLayer::new".to_string(),
                message: format!(
                    "num_channels ({}) must be divisible by group_count ({})",
                    num_channels, group_count
                ),
            });
        }
        Ok(Self {
            group_count,
            num_channels,
            epsilon,
            gamma: None,
            beta: None,
        })
    }

    /// Set the affine parameters (gamma and beta) for per-channel scaling and bias.
    ///
    /// # Arguments
    /// * `gamma` - Per-channel scale factors (length must equal num_channels)
    /// * `beta` - Per-channel bias values (length must equal num_channels)
    ///
    /// # Errors
    /// Returns `PhiMlError::Config` if gamma or beta length doesn't match num_channels.
    pub fn with_affine(
        mut self,
        gamma: Vec<f64>,
        beta: Vec<f64>,
    ) -> Result<Self, PhiMlError> {
        if gamma.len() != self.num_channels {
            return Err(PhiMlError::Config {
                operation: "MLCGroupNormalizationLayer::with_affine".to_string(),
                message: format!(
                    "gamma length ({}) must equal num_channels ({})",
                    gamma.len(), self.num_channels
                ),
            });
        }
        if beta.len() != self.num_channels {
            return Err(PhiMlError::Config {
                operation: "MLCGroupNormalizationLayer::with_affine".to_string(),
                message: format!(
                    "beta length ({}) must equal num_channels ({})",
                    beta.len(), self.num_channels
                ),
            });
        }
        self.gamma = Some(gamma);
        self.beta = Some(beta);
        Ok(self)
    }

    /// Execute the forward pass of group normalization.
    ///
    /// Conceptually reshapes `[N, C, H, W]` → `[N, G, C/G, H, W]`, normalizes
    /// per-group (mean=0, variance=1), then applies optional affine transform.
    ///
    /// # Arguments
    /// * `input` - Flat f64 slice representing the input tensor in row-major order
    /// * `input_shape` - Shape as `(batch, channels, height, width)`
    ///
    /// # Returns
    /// A `Vec<f64>` containing the normalized output in row-major order.
    ///
    /// # Errors
    /// Returns `PhiMlError::InvalidDimensions` if input length doesn't match shape
    /// or if channels doesn't match `num_channels`.
    pub fn forward(
        &self,
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let expected_len = batch * channels * height * width;

        if input.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGroupNormalizationLayer::forward".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(), input_shape, expected_len
                ),
            });
        }
        if channels != self.num_channels {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGroupNormalizationLayer::forward".to_string(),
                message: format!(
                    "Input channels ({}) doesn't match num_channels ({})",
                    channels, self.num_channels
                ),
            });
        }

        let channels_per_group = channels / self.group_count;
        let spatial_size = height * width;
        let group_size = channels_per_group * spatial_size;
        let mut output = vec![0.0f64; expected_len];

        for b in 0..batch {
            for g in 0..self.group_count {
                // Compute mean for this group
                let mut sum = 0.0f64;
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    for s in 0..spatial_size {
                        sum += input[base + s];
                    }
                }
                let mean = sum / group_size as f64;

                // Compute variance for this group
                let mut var_sum = 0.0f64;
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    for s in 0..spatial_size {
                        let diff = input[base + s] - mean;
                        var_sum += diff * diff;
                    }
                }
                let variance = var_sum / group_size as f64;
                let inv_std = 1.0 / (variance + self.epsilon).sqrt();

                // Normalize and apply affine transform
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    let gamma_c = self.gamma.as_ref().map_or(1.0, |g| g[c]);
                    let beta_c = self.beta.as_ref().map_or(0.0, |b| b[c]);
                    for s in 0..spatial_size {
                        let normalized = (input[base + s] - mean) * inv_std;
                        output[base + s] = gamma_c * normalized + beta_c;
                    }
                }
            }
        }

        // Check for NaN/Inf in output
        let output_f32: Vec<f32> = output.iter().map(|&v| v as f32).collect();
        check_nan_inf(&output_f32, "MLCGroupNormalizationLayer::forward")?;

        Ok(output)
    }

    /// Execute the backward pass of group normalization, computing input gradients.
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of the loss with respect to the layer output
    /// * `input` - The original input to the forward pass
    /// * `input_shape` - Shape as `(batch, channels, height, width)`
    ///
    /// # Returns
    /// A `Vec<f64>` containing the gradient with respect to the input.
    pub fn backward(
        &self,
        grad_output: &[f64],
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let expected_len = batch * channels * height * width;

        if grad_output.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGroupNormalizationLayer::backward".to_string(),
                message: format!(
                    "grad_output length {} doesn't match shape {:?} (expected {})",
                    grad_output.len(), input_shape, expected_len
                ),
            });
        }
        if input.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGroupNormalizationLayer::backward".to_string(),
                message: format!(
                    "input length {} doesn't match shape {:?} (expected {})",
                    input.len(), input_shape, expected_len
                ),
            });
        }

        let channels_per_group = channels / self.group_count;
        let spatial_size = height * width;
        let group_size = channels_per_group * spatial_size;
        let n = group_size as f64;
        let mut grad_input = vec![0.0f64; expected_len];

        for b in 0..batch {
            for g in 0..self.group_count {
                // Recompute mean and variance for this group
                let mut sum = 0.0f64;
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    for s in 0..spatial_size {
                        sum += input[base + s];
                    }
                }
                let mean = sum / n;

                let mut var_sum = 0.0f64;
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    for s in 0..spatial_size {
                        let diff = input[base + s] - mean;
                        var_sum += diff * diff;
                    }
                }
                let variance = var_sum / n;
                let inv_std = 1.0 / (variance + self.epsilon).sqrt();

                // Compute sum of grad_output * gamma and
                // sum of grad_output * gamma * x_hat for this group
                let mut sum_dy_gamma = 0.0f64;
                let mut sum_dy_gamma_xhat = 0.0f64;
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    let gamma_c = self.gamma.as_ref().map_or(1.0, |gm| gm[c]);
                    for s in 0..spatial_size {
                        let x_hat = (input[base + s] - mean) * inv_std;
                        let dy = grad_output[base + s];
                        sum_dy_gamma += dy * gamma_c;
                        sum_dy_gamma_xhat += dy * gamma_c * x_hat;
                    }
                }

                // Compute gradient for each element in the group
                for c_in_group in 0..channels_per_group {
                    let c = g * channels_per_group + c_in_group;
                    let base = b * channels * spatial_size + c * spatial_size;
                    let gamma_c = self.gamma.as_ref().map_or(1.0, |gm| gm[c]);
                    for s in 0..spatial_size {
                        let x_hat = (input[base + s] - mean) * inv_std;
                        let dy = grad_output[base + s];
                        // d/dx = inv_std/N * (N*dy*gamma - sum_dy_gamma
                        //         - x_hat * sum_dy_gamma_xhat)
                        grad_input[base + s] = inv_std / n
                            * (n * dy * gamma_c
                                - sum_dy_gamma
                                - x_hat * sum_dy_gamma_xhat);
                    }
                }
            }
        }

        Ok(grad_input)
    }
}

/// Instance normalization layer — a special case of group normalization where
/// `group_count` equals `num_channels`, so each channel is normalized independently.
///
/// Input shape: `[batch, channels, height, width]`
/// Output shape: same as input
///
/// Each channel in each sample is normalized to have mean 0 and variance 1,
/// then an optional affine transform is applied.
#[derive(Debug, Clone)]
pub struct MLCInstanceNormalizationLayer {
    /// The underlying group normalization layer with group_count = num_channels.
    inner: MLCGroupNormalizationLayer,
}

impl MLCInstanceNormalizationLayer {
    /// Create a new instance normalization layer.
    ///
    /// # Arguments
    /// * `num_channels` - Number of input channels (each normalized independently)
    /// * `epsilon` - Small constant for numerical stability (typically 1e-5)
    pub fn new(num_channels: usize, epsilon: f64) -> Result<Self, PhiMlError> {
        // Instance norm = group norm with group_count = num_channels
        let inner = MLCGroupNormalizationLayer::new(
            num_channels,
            num_channels,
            epsilon,
        )?;
        Ok(Self { inner })
    }

    /// Set the affine parameters (gamma and beta) for per-channel scaling and bias.
    ///
    /// # Arguments
    /// * `gamma` - Per-channel scale factors (length must equal num_channels)
    /// * `beta` - Per-channel bias values (length must equal num_channels)
    pub fn with_affine(
        mut self,
        gamma: Vec<f64>,
        beta: Vec<f64>,
    ) -> Result<Self, PhiMlError> {
        self.inner = self.inner.with_affine(gamma, beta)?;
        Ok(self)
    }

    /// Execute the forward pass of instance normalization.
    ///
    /// Each channel is normalized independently to have mean 0 and variance 1.
    ///
    /// # Arguments
    /// * `input` - Flat f64 slice representing the input tensor
    /// * `input_shape` - Shape as `(batch, channels, height, width)`
    ///
    /// # Returns
    /// A `Vec<f64>` containing the normalized output.
    pub fn forward(
        &self,
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        self.inner.forward(input, input_shape)
    }

    /// Execute the backward pass of instance normalization.
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of the loss with respect to the layer output
    /// * `input` - The original input to the forward pass
    /// * `input_shape` - Shape as `(batch, channels, height, width)`
    ///
    /// # Returns
    /// A `Vec<f64>` containing the gradient with respect to the input.
    pub fn backward(
        &self,
        grad_output: &[f64],
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        self.inner.backward(grad_output, input, input_shape)
    }

    /// Get the number of channels this layer normalizes.
    pub fn num_channels(&self) -> usize {
        self.inner.num_channels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_norm_creation_valid() {
        let layer = MLCGroupNormalizationLayer::new(4, 8, 1e-5);
        assert!(layer.is_ok());
        let layer = layer.unwrap();
        assert_eq!(layer.group_count, 4);
        assert_eq!(layer.num_channels, 8);
    }

    #[test]
    fn test_group_norm_creation_not_divisible() {
        let result = MLCGroupNormalizationLayer::new(3, 8, 1e-5);
        assert!(result.is_err());
    }

    #[test]
    fn test_group_norm_creation_zero_groups() {
        let result = MLCGroupNormalizationLayer::new(0, 8, 1e-5);
        assert!(result.is_err());
    }

    #[test]
    fn test_group_norm_creation_zero_channels() {
        let result = MLCGroupNormalizationLayer::new(2, 0, 1e-5);
        assert!(result.is_err());
    }

    #[test]
    fn test_group_norm_forward_basic() {
        // 1 batch, 4 channels, 2x2 spatial, 2 groups (2 channels per group)
        let layer = MLCGroupNormalizationLayer::new(2, 4, 1e-5).unwrap();
        // Each group has 2 channels * 4 spatial = 8 elements
        let input: Vec<f64> = vec![
            // Channel 0: [1, 2, 3, 4]
            1.0, 2.0, 3.0, 4.0,
            // Channel 1: [5, 6, 7, 8]
            5.0, 6.0, 7.0, 8.0,
            // Channel 2: [9, 10, 11, 12]
            9.0, 10.0, 11.0, 12.0,
            // Channel 3: [13, 14, 15, 16]
            13.0, 14.0, 15.0, 16.0,
        ];
        let output = layer.forward(&input, (1, 4, 2, 2)).unwrap();
        assert_eq!(output.len(), 16);

        // Group 0 (channels 0,1): values [1..8], mean=4.5, var=5.25
        // Group 1 (channels 2,3): values [9..16], mean=12.5, var=5.25
        // Check that output for group 0 has mean ~0
        let group0_sum: f64 = output[0..8].iter().sum();
        assert!((group0_sum).abs() < 1e-10);
        let group1_sum: f64 = output[8..16].iter().sum();
        assert!((group1_sum).abs() < 1e-10);
    }

    #[test]
    fn test_group_norm_with_affine() {
        let layer = MLCGroupNormalizationLayer::new(2, 4, 1e-5)
            .unwrap()
            .with_affine(
                vec![2.0, 2.0, 2.0, 2.0],
                vec![1.0, 1.0, 1.0, 1.0],
            )
            .unwrap();
        let input: Vec<f64> = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
            13.0, 14.0, 15.0, 16.0,
        ];
        let output = layer.forward(&input, (1, 4, 2, 2)).unwrap();
        // With gamma=2, beta=1: output = 2 * normalized + 1
        // Mean of output per group should be 1.0 (beta)
        let group0_mean: f64 = output[0..8].iter().sum::<f64>() / 8.0;
        assert!((group0_mean - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_group_norm_affine_wrong_length() {
        let layer = MLCGroupNormalizationLayer::new(2, 4, 1e-5).unwrap();
        let result = layer.with_affine(vec![1.0, 1.0], vec![0.0, 0.0, 0.0, 0.0]);
        assert!(result.is_err());
    }

    #[test]
    fn test_group_norm_input_length_mismatch() {
        let layer = MLCGroupNormalizationLayer::new(2, 4, 1e-5).unwrap();
        let input = vec![1.0, 2.0, 3.0]; // wrong length
        let result = layer.forward(&input, (1, 4, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_group_norm_channel_mismatch() {
        let layer = MLCGroupNormalizationLayer::new(2, 4, 1e-5).unwrap();
        // Shape says 2 channels but layer expects 4
        let input = vec![1.0; 8];
        let result = layer.forward(&input, (1, 2, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_instance_norm_creation() {
        let layer = MLCInstanceNormalizationLayer::new(4, 1e-5);
        assert!(layer.is_ok());
        assert_eq!(layer.unwrap().num_channels(), 4);
    }

    #[test]
    fn test_instance_norm_forward_zero_mean_unit_variance() {
        // Instance norm: each channel normalized independently
        // 1 batch, 2 channels, 3x3 spatial
        let layer = MLCInstanceNormalizationLayer::new(2, 1e-5).unwrap();
        let input: Vec<f64> = vec![
            // Channel 0: 9 values
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0,
            // Channel 1: 9 values
            10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0,
        ];
        let output = layer.forward(&input, (1, 2, 3, 3)).unwrap();
        assert_eq!(output.len(), 18);

        // Check channel 0: mean should be ~0
        let ch0_mean: f64 = output[0..9].iter().sum::<f64>() / 9.0;
        assert!(ch0_mean.abs() < 1e-10);

        // Check channel 0: variance should be ~1
        let ch0_var: f64 = output[0..9].iter()
            .map(|x| (x - ch0_mean) * (x - ch0_mean))
            .sum::<f64>() / 9.0;
        assert!((ch0_var - 1.0).abs() < 1e-5);

        // Check channel 1: mean should be ~0
        let ch1_mean: f64 = output[9..18].iter().sum::<f64>() / 9.0;
        assert!(ch1_mean.abs() < 1e-10);

        // Check channel 1: variance should be ~1
        let ch1_var: f64 = output[9..18].iter()
            .map(|x| (x - ch1_mean) * (x - ch1_mean))
            .sum::<f64>() / 9.0;
        assert!((ch1_var - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_instance_norm_multi_batch() {
        // 2 batches, 2 channels, 2x2 spatial
        let layer = MLCInstanceNormalizationLayer::new(2, 1e-5).unwrap();
        let input: Vec<f64> = vec![
            // Batch 0, Channel 0
            1.0, 3.0, 5.0, 7.0,
            // Batch 0, Channel 1
            2.0, 4.0, 6.0, 8.0,
            // Batch 1, Channel 0
            10.0, 20.0, 30.0, 40.0,
            // Batch 1, Channel 1
            -1.0, -2.0, -3.0, -4.0,
        ];
        let output = layer.forward(&input, (2, 2, 2, 2)).unwrap();
        assert_eq!(output.len(), 16);

        // Each channel in each batch should have mean ~0
        for b in 0..2 {
            for c in 0..2 {
                let start = b * 2 * 4 + c * 4;
                let end = start + 4;
                let mean: f64 = output[start..end].iter().sum::<f64>() / 4.0;
                assert!(mean.abs() < 1e-10,
                    "batch={}, channel={}: mean={}", b, c, mean);
            }
        }
    }

    #[test]
    fn test_instance_norm_with_affine() {
        let layer = MLCInstanceNormalizationLayer::new(2, 1e-5)
            .unwrap()
            .with_affine(vec![3.0, 0.5], vec![10.0, -5.0])
            .unwrap();
        let input: Vec<f64> = vec![
            1.0, 2.0, 3.0, 4.0,
            10.0, 20.0, 30.0, 40.0,
        ];
        let output = layer.forward(&input, (1, 2, 2, 2)).unwrap();

        // Channel 0: gamma=3, beta=10 -> mean of output should be 10
        let ch0_mean: f64 = output[0..4].iter().sum::<f64>() / 4.0;
        assert!((ch0_mean - 10.0).abs() < 1e-10);

        // Channel 1: gamma=0.5, beta=-5 -> mean of output should be -5
        let ch1_mean: f64 = output[4..8].iter().sum::<f64>() / 4.0;
        assert!((ch1_mean - (-5.0)).abs() < 1e-10);
    }

    #[test]
    fn test_group_norm_backward_basic() {
        let layer = MLCGroupNormalizationLayer::new(1, 2, 1e-5).unwrap();
        let input: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let grad_output: Vec<f64> = vec![1.0; 8];
        let grad_input = layer.backward(&grad_output, &input, (1, 2, 2, 2)).unwrap();
        assert_eq!(grad_input.len(), 8);
        // Sum of gradients in a group should be ~0 for uniform grad_output
        let sum: f64 = grad_input.iter().sum();
        assert!(sum.abs() < 1e-10);
    }

    #[test]
    fn test_backward_grad_length_mismatch() {
        let layer = MLCGroupNormalizationLayer::new(2, 4, 1e-5).unwrap();
        let input = vec![1.0; 16];
        let grad_output = vec![1.0; 8]; // wrong length
        let result = layer.backward(&grad_output, &input, (1, 4, 2, 2));
        assert!(result.is_err());
    }
}
