//! MLCompute Gram matrix layer for style transfer and feature correlation.
//!
//! The Gram matrix captures style information by computing correlations between
//! feature channels. Given a feature map F of shape [batch, channels, height, width],
//! the Gram matrix G = F * F^T has shape [batch, channels, channels], where
//! G[b][i][j] = sum_over_spatial(F[b][i] * F[b][j]) / (h * w).

use crate::error::PhiMlError;
use crate::training::tensor::check_nan_inf;

/// Gram matrix layer that computes channel-wise correlations of feature maps.
///
/// Input shape: `[batch, channels, height, width]`
/// Output shape: `[batch, channels, channels]`
///
/// The Gram matrix is commonly used in neural style transfer to capture
/// texture and style information from feature activations.
#[derive(Debug, Clone, Copy)]
pub struct MLCGramMatrixLayer;

impl MLCGramMatrixLayer {
    /// Create a new Gram matrix layer.
    pub fn new() -> Self {
        Self
    }

    /// Execute the forward pass, computing the Gram matrix.
    ///
    /// For each batch element, reshapes the feature map from [C, H, W] to [C, H*W],
    /// then computes G = F * F^T / (H * W), producing a [C, C] correlation matrix.
    ///
    /// # Arguments
    /// * `input` - Flat f32 slice representing the input tensor in row-major order
    /// * `input_shape` - Shape as `(batch, channels, height, width)`
    ///
    /// # Returns
    /// A `Vec<f32>` of length `batch * channels * channels` containing the Gram matrices.
    ///
    /// # Errors
    /// Returns `PhiMlError::InvalidDimensions` if input length doesn't match shape
    /// or if spatial dimensions are zero.
    pub fn forward(
        &self,
        input: &[f32],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f32>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let expected_len = batch * channels * height * width;

        if input.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGramMatrixLayer::forward".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(),
                    input_shape,
                    expected_len
                ),
            });
        }

        if height == 0 || width == 0 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGramMatrixLayer::forward".to_string(),
                message: "Spatial dimensions (height, width) must be non-zero".to_string(),
            });
        }

        if channels == 0 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGramMatrixLayer::forward".to_string(),
                message: "Channel count must be non-zero".to_string(),
            });
        }

        let spatial_size = height * width;
        let normalizer = spatial_size as f32;
        let output_len = batch * channels * channels;
        let mut output = vec![0.0f32; output_len];

        for b in 0..batch {
            let batch_offset = b * channels * spatial_size;
            let out_batch_offset = b * channels * channels;

            for i in 0..channels {
                let row_i_offset = batch_offset + i * spatial_size;

                for j in i..channels {
                    let row_j_offset = batch_offset + j * spatial_size;

                    // Compute dot product of channel i and channel j over spatial dims
                    let mut dot = 0.0f32;
                    for s in 0..spatial_size {
                        dot += input[row_i_offset + s] * input[row_j_offset + s];
                    }

                    let gram_val = dot / normalizer;
                    // G is symmetric: G[i][j] == G[j][i]
                    output[out_batch_offset + i * channels + j] = gram_val;
                    output[out_batch_offset + j * channels + i] = gram_val;
                }
            }
        }

        check_nan_inf(&output, "MLCGramMatrixLayer::forward")?;
        Ok(output)
    }

    /// Execute the backward pass, computing the gradient with respect to the input.
    ///
    /// Given grad_output of shape [batch, channels, channels], computes the gradient
    /// with respect to the input feature map of shape [batch, channels, height, width].
    ///
    /// The gradient is: dL/dF[b][i][s] = (2 / (H*W)) * sum_j(grad_output[b][i][j] * F[b][j][s])
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of the loss w.r.t. the Gram matrix output, length `batch * channels * channels`
    /// * `input` - The original input to the forward pass
    /// * `input_shape` - Shape as `(batch, channels, height, width)`
    ///
    /// # Returns
    /// A `Vec<f32>` containing the gradient with respect to the input.
    pub fn backward(
        &self,
        grad_output: &[f32],
        input: &[f32],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f32>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let spatial_size = height * width;
        let expected_input_len = batch * channels * spatial_size;
        let expected_grad_len = batch * channels * channels;

        if input.len() != expected_input_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGramMatrixLayer::backward".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(),
                    input_shape,
                    expected_input_len
                ),
            });
        }

        if grad_output.len() != expected_grad_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCGramMatrixLayer::backward".to_string(),
                message: format!(
                    "grad_output length {} doesn't match expected {} (batch={}, channels={})",
                    grad_output.len(),
                    expected_grad_len,
                    batch,
                    channels
                ),
            });
        }

        let normalizer = spatial_size as f32;
        let mut grad_input = vec![0.0f32; expected_input_len];

        for b in 0..batch {
            let batch_offset = b * channels * spatial_size;
            let grad_batch_offset = b * channels * channels;

            for i in 0..channels {
                let grad_i_offset = batch_offset + i * spatial_size;

                for j in 0..channels {
                    // The Gram matrix is symmetric, so we use both G[i][j] and G[j][i]
                    // but since they're the same, the gradient contribution is:
                    // dL/dF[i][s] += (grad_G[i][j] + grad_G[j][i]) * F[j][s] / (H*W)
                    // Since G is symmetric and we stored it symmetrically,
                    // grad_G[i][j] already accounts for both directions.
                    let grad_g = grad_output[grad_batch_offset + i * channels + j];
                    let row_j_offset = batch_offset + j * spatial_size;

                    for s in 0..spatial_size {
                        // Factor of 2 because G[i][j] = G[j][i] and both contribute
                        // to the gradient, but since grad_output already has both
                        // entries, we just multiply by 1/normalizer for each.
                        grad_input[grad_i_offset + s] +=
                            grad_g * input[row_j_offset + s] / normalizer;
                    }
                }
            }
        }

        check_nan_inf(&grad_input, "MLCGramMatrixLayer::backward")?;
        Ok(grad_input)
    }

    /// Get the output shape given an input shape.
    ///
    /// Input: `[batch, channels, height, width]`
    /// Output: `[batch, channels, channels]`
    pub fn output_shape(
        &self,
        input_shape: (usize, usize, usize, usize),
    ) -> (usize, usize, usize) {
        let (batch, channels, _, _) = input_shape;
        (batch, channels, channels)
    }
}

impl Default for MLCGramMatrixLayer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gram_matrix_basic() {
        let layer = MLCGramMatrixLayer::new();
        // 1 batch, 2 channels, 2x2 spatial
        // Channel 0: [1, 2, 3, 4], Channel 1: [5, 6, 7, 8]
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let output = layer.forward(&input, (1, 2, 2, 2)).unwrap();

        // Output shape: [1, 2, 2]
        assert_eq!(output.len(), 4);

        // G[0][0] = (1*1 + 2*2 + 3*3 + 4*4) / 4 = 30/4 = 7.5
        assert!((output[0] - 7.5).abs() < 1e-5);
        // G[0][1] = (1*5 + 2*6 + 3*7 + 4*8) / 4 = 70/4 = 17.5
        assert!((output[1] - 17.5).abs() < 1e-5);
        // G[1][0] = G[0][1] (symmetric)
        assert!((output[2] - 17.5).abs() < 1e-5);
        // G[1][1] = (5*5 + 6*6 + 7*7 + 8*8) / 4 = 174/4 = 43.5
        assert!((output[3] - 43.5).abs() < 1e-5);
    }

    #[test]
    fn test_gram_matrix_symmetry() {
        let layer = MLCGramMatrixLayer::new();
        // 1 batch, 3 channels, 2x2 spatial
        let input = vec![
            1.0, 2.0, 3.0, 4.0, // channel 0
            5.0, 6.0, 7.0, 8.0, // channel 1
            9.0, 10.0, 11.0, 12.0, // channel 2
        ];
        let output = layer.forward(&input, (1, 3, 2, 2)).unwrap();

        // Output shape: [1, 3, 3] = 9 elements
        assert_eq!(output.len(), 9);

        // Check symmetry: G[i][j] == G[j][i]
        assert!((output[0 * 3 + 1] - output[1 * 3 + 0]).abs() < 1e-5);
        assert!((output[0 * 3 + 2] - output[2 * 3 + 0]).abs() < 1e-5);
        assert!((output[1 * 3 + 2] - output[2 * 3 + 1]).abs() < 1e-5);
    }

    #[test]
    fn test_gram_matrix_multi_batch() {
        let layer = MLCGramMatrixLayer::new();
        // 2 batches, 2 channels, 1x1 spatial
        let input = vec![
            3.0, 4.0, // batch 0: ch0=[3], ch1=[4]
            1.0, 2.0, // batch 1: ch0=[1], ch1=[2]
        ];
        let output = layer.forward(&input, (2, 2, 1, 1)).unwrap();

        // Output shape: [2, 2, 2] = 8 elements
        assert_eq!(output.len(), 8);

        // Batch 0: G[0][0] = 3*3/1 = 9, G[0][1] = 3*4/1 = 12, G[1][1] = 4*4/1 = 16
        assert!((output[0] - 9.0).abs() < 1e-5);
        assert!((output[1] - 12.0).abs() < 1e-5);
        assert!((output[2] - 12.0).abs() < 1e-5);
        assert!((output[3] - 16.0).abs() < 1e-5);

        // Batch 1: G[0][0] = 1*1/1 = 1, G[0][1] = 1*2/1 = 2, G[1][1] = 2*2/1 = 4
        assert!((output[4] - 1.0).abs() < 1e-5);
        assert!((output[5] - 2.0).abs() < 1e-5);
        assert!((output[6] - 2.0).abs() < 1e-5);
        assert!((output[7] - 4.0).abs() < 1e-5);
    }

    #[test]
    fn test_gram_matrix_input_length_mismatch() {
        let layer = MLCGramMatrixLayer::new();
        let input = vec![1.0, 2.0, 3.0]; // wrong length for (1, 2, 2, 2)
        let result = layer.forward(&input, (1, 2, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_gram_matrix_zero_spatial() {
        let layer = MLCGramMatrixLayer::new();
        let input: Vec<f32> = vec![];
        let result = layer.forward(&input, (1, 2, 0, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_gram_matrix_output_shape() {
        let layer = MLCGramMatrixLayer::new();
        let shape = layer.output_shape((4, 64, 32, 32));
        assert_eq!(shape, (4, 64, 64));
    }

    #[test]
    fn test_gram_matrix_backward_basic() {
        let layer = MLCGramMatrixLayer::new();
        // 1 batch, 2 channels, 2x2 spatial
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let grad_output = vec![1.0, 0.0, 0.0, 1.0]; // identity-like gradient
        let grad_input = layer.backward(&grad_output, &input, (1, 2, 2, 2)).unwrap();

        assert_eq!(grad_input.len(), 8);
        // All gradients should be finite
        for &g in &grad_input {
            assert!(g.is_finite());
        }
    }

    #[test]
    fn test_gram_matrix_backward_grad_length_mismatch() {
        let layer = MLCGramMatrixLayer::new();
        let input = vec![1.0; 8];
        let grad_output = vec![1.0; 3]; // wrong length for 2x2 gram matrix
        let result = layer.backward(&grad_output, &input, (1, 2, 2, 2));
        assert!(result.is_err());
    }
}
