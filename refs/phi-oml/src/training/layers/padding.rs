//! MLCPaddingLayer — spatial padding for 4D tensors.
//!
//! Supports zero, reflection, and replication padding modes with configurable
//! padding amounts per spatial dimension (top, bottom, left, right).

use crate::error::PhiMlError;

/// Padding mode for spatial padding operations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PaddingMode {
    /// Fill padded regions with 0.0.
    Zero,
    /// Mirror values at boundaries (does not repeat the edge value).
    Reflection,
    /// Repeat edge values into padded regions.
    Replication,
}

/// Padding configuration specifying amounts per spatial dimension.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaddingConfig {
    /// Padding added to the top of the height dimension.
    pub top: usize,
    /// Padding added to the bottom of the height dimension.
    pub bottom: usize,
    /// Padding added to the left of the width dimension.
    pub left: usize,
    /// Padding added to the right of the width dimension.
    pub right: usize,
}

/// MLCompute padding layer that adds spatial padding to 4D tensors.
///
/// Input shape: `[batch, channels, height, width]`
/// Output shape: `[batch, channels, height + top + bottom, width + left + right]`
#[derive(Debug, Clone)]
pub struct MLCPaddingLayer {
    /// The padding mode (Zero, Reflection, Replication).
    pub mode: PaddingMode,
    /// Padding amounts: (top, bottom, left, right).
    pub padding: (usize, usize, usize, usize),
}

impl MLCPaddingLayer {
    /// Create a new padding layer with the specified mode and padding amounts.
    pub fn new(mode: PaddingMode, padding: (usize, usize, usize, usize)) -> Self {
        Self { mode, padding }
    }

    /// Compute the output shape given an input shape.
    ///
    /// Input shape must be `[batch, channels, height, width]`.
    pub fn output_shape(
        &self,
        input_shape: (usize, usize, usize, usize),
    ) -> (usize, usize, usize, usize) {
        let (batch, channels, height, width) = input_shape;
        let (top, bottom, left, right) = self.padding;
        (batch, channels, height + top + bottom, width + left + right)
    }

    /// Execute the forward pass, applying spatial padding to the input tensor.
    ///
    /// # Arguments
    /// * `input` - A flat slice of f64 values in row-major order.
    /// * `input_shape` - The shape as `(batch, channels, height, width)`.
    ///
    /// # Returns
    /// A `Vec<f64>` containing the padded output in row-major order.
    ///
    /// # Errors
    /// Returns `PhiMlError::InvalidDimensions` if the input length doesn't match the shape,
    /// or if reflection padding exceeds the spatial dimensions.
    pub fn forward(
        &self,
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let expected_len = batch * channels * height * width;

        if input.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCPaddingLayer::forward".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(),
                    input_shape,
                    expected_len
                ),
            });
        }

        let (top, bottom, left, right) = self.padding;

        // Reflection padding requires spatial dims > padding amount
        if self.mode == PaddingMode::Reflection {
            if top >= height || bottom >= height {
                return Err(PhiMlError::InvalidDimensions {
                    operation: "MLCPaddingLayer::forward".to_string(),
                    message: format!(
                        "Reflection padding top={}/bottom={} must be less than height={}",
                        top, bottom, height
                    ),
                });
            }
            if left >= width || right >= width {
                return Err(PhiMlError::InvalidDimensions {
                    operation: "MLCPaddingLayer::forward".to_string(),
                    message: format!(
                        "Reflection padding left={}/right={} must be less than width={}",
                        left, right, width
                    ),
                });
            }
        }

        let out_h = height + top + bottom;
        let out_w = width + left + right;
        let out_len = batch * channels * out_h * out_w;
        let mut output = vec![0.0f64; out_len];

        for b in 0..batch {
            for c in 0..channels {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let value = self.sample_input(
                            input, batch, channels, height, width, b, c, oh, ow, top, left,
                        );
                        let out_idx = b * channels * out_h * out_w
                            + c * out_h * out_w
                            + oh * out_w
                            + ow;
                        output[out_idx] = value;
                    }
                }
            }
        }

        Ok(output)
    }

    /// Sample a value from the input tensor for the given output position,
    /// applying the appropriate padding mode.
    #[inline]
    fn sample_input(
        &self,
        input: &[f64],
        _batch: usize,
        channels: usize,
        height: usize,
        width: usize,
        b: usize,
        c: usize,
        oh: usize,
        ow: usize,
        top: usize,
        left: usize,
    ) -> f64 {
        // Convert output coordinates to input coordinates
        let ih = oh as isize - top as isize;
        let iw = ow as isize - left as isize;

        // Check if we're in the original (non-padded) region
        if ih >= 0 && ih < height as isize && iw >= 0 && iw < width as isize {
            let idx = b * channels * height * width
                + c * height * width
                + ih as usize * width
                + iw as usize;
            return input[idx];
        }

        // We're in a padded region — apply the padding mode
        match self.mode {
            PaddingMode::Zero => 0.0,
            PaddingMode::Reflection => {
                let reflected_h = reflect_index(ih, height);
                let reflected_w = reflect_index(iw, width);
                let idx = b * channels * height * width
                    + c * height * width
                    + reflected_h * width
                    + reflected_w;
                input[idx]
            }
            PaddingMode::Replication => {
                let clamped_h = ih.max(0).min(height as isize - 1) as usize;
                let clamped_w = iw.max(0).min(width as isize - 1) as usize;
                let idx = b * channels * height * width
                    + c * height * width
                    + clamped_h * width
                    + clamped_w;
                input[idx]
            }
        }
    }
}

/// Reflect an index that is out of bounds back into [0, size).
/// Uses the formula: for negative indices, reflect around 0;
/// for indices >= size, reflect around size-1.
/// Reflection does NOT repeat the boundary value.
#[inline]
fn reflect_index(idx: isize, size: usize) -> usize {
    if idx < 0 {
        // Reflect: -1 -> 1, -2 -> 2, etc.
        (-idx) as usize
    } else if idx >= size as isize {
        // Reflect: size -> size-2, size+1 -> size-3, etc.
        let overflow = idx as usize - size;
        size - 2 - overflow
    } else {
        idx as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_padding_basic() {
        // 1x1x2x2 input
        let input = vec![1.0, 2.0, 3.0, 4.0];
        let layer = MLCPaddingLayer::new(PaddingMode::Zero, (1, 1, 1, 1));

        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        let (_, _, out_h, out_w) = layer.output_shape((1, 1, 2, 2));
        assert_eq!(out_h, 4);
        assert_eq!(out_w, 4);
        assert_eq!(output.len(), 16);

        // Top row should be zeros
        assert_eq!(&output[0..4], &[0.0, 0.0, 0.0, 0.0]);
        // Middle rows: 0, original, 0
        assert_eq!(&output[4..8], &[0.0, 1.0, 2.0, 0.0]);
        assert_eq!(&output[8..12], &[0.0, 3.0, 4.0, 0.0]);
        // Bottom row should be zeros
        assert_eq!(&output[12..16], &[0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn test_replication_padding() {
        // 1x1x2x2 input
        let input = vec![1.0, 2.0, 3.0, 4.0];
        let layer = MLCPaddingLayer::new(PaddingMode::Replication, (1, 1, 1, 1));

        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        assert_eq!(output.len(), 16);

        // Top-left corner should replicate input[0,0] = 1.0
        assert_eq!(output[0], 1.0);
        // Top-right corner should replicate input[0,1] = 2.0
        assert_eq!(output[3], 2.0);
        // Bottom-left corner should replicate input[1,0] = 3.0
        assert_eq!(output[12], 3.0);
        // Bottom-right corner should replicate input[1,1] = 4.0
        assert_eq!(output[15], 4.0);
    }

    #[test]
    fn test_reflection_padding() {
        // 1x1x3x3 input
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let layer = MLCPaddingLayer::new(PaddingMode::Reflection, (1, 1, 1, 1));

        let output = layer.forward(&input, (1, 1, 3, 3)).unwrap();
        let (_, _, out_h, out_w) = layer.output_shape((1, 1, 3, 3));
        assert_eq!(out_h, 5);
        assert_eq!(out_w, 5);
        assert_eq!(output.len(), 25);

        // The center 3x3 should be the original
        assert_eq!(output[6], 1.0); // row 1, col 1
        assert_eq!(output[7], 2.0);
        assert_eq!(output[8], 3.0);
        assert_eq!(output[11], 4.0);
        assert_eq!(output[12], 5.0);
        assert_eq!(output[13], 6.0);
        assert_eq!(output[16], 7.0);
        assert_eq!(output[17], 8.0);
        assert_eq!(output[18], 9.0);

        // Top row reflects row 1 (index 1 in input): [4, 5, 6] -> reflected
        // output[0..5] is the top padded row
        // oh=0, top=1, so ih = 0-1 = -1 -> reflect to 1
        // Row 1 of input is [4, 5, 6]
        // For ow=1 (left=1): iw = 1-1 = 0 -> in bounds -> input row1, col0 = 4
        assert_eq!(output[6], 1.0); // This is the original center
        // oh=0: ih=-1 -> reflect_index(-1, 3) = 1 (row index 1 = [4,5,6])
        // ow=0: iw=-1 -> reflect_index(-1, 3) = 1 (col index 1 = 5 from row 1)
        assert_eq!(output[0], 5.0);
        // ow=1: iw=0 -> in bounds, row 1 col 0 = 4
        assert_eq!(output[1], 4.0);
    }

    #[test]
    fn test_reflection_padding_exceeds_dims() {
        let input = vec![1.0, 2.0, 3.0, 4.0];
        // Padding of 2 on a height of 2 should fail for reflection
        let layer = MLCPaddingLayer::new(PaddingMode::Reflection, (2, 0, 0, 0));
        let result = layer.forward(&input, (1, 1, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_output_shape() {
        let layer = MLCPaddingLayer::new(PaddingMode::Zero, (2, 3, 1, 4));
        let shape = layer.output_shape((2, 3, 10, 10));
        assert_eq!(shape, (2, 3, 15, 15));
    }

    #[test]
    fn test_input_length_mismatch() {
        let input = vec![1.0, 2.0, 3.0]; // wrong length for 1x1x2x2
        let layer = MLCPaddingLayer::new(PaddingMode::Zero, (1, 1, 1, 1));
        let result = layer.forward(&input, (1, 1, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_batched_padding() {
        // 2x1x2x2 input (2 batches)
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let layer = MLCPaddingLayer::new(PaddingMode::Zero, (1, 0, 0, 1));

        let output = layer.forward(&input, (2, 1, 2, 2)).unwrap();
        let (b, c, h, w) = layer.output_shape((2, 1, 2, 2));
        assert_eq!((b, c, h, w), (2, 1, 3, 3));
        assert_eq!(output.len(), 2 * 1 * 3 * 3);

        // First batch: top row zeros, then [1,2,0], [3,4,0]
        assert_eq!(&output[0..3], &[0.0, 0.0, 0.0]);
        assert_eq!(&output[3..6], &[1.0, 2.0, 0.0]);
        assert_eq!(&output[6..9], &[3.0, 4.0, 0.0]);

        // Second batch: top row zeros, then [5,6,0], [7,8,0]
        assert_eq!(&output[9..12], &[0.0, 0.0, 0.0]);
        assert_eq!(&output[12..15], &[5.0, 6.0, 0.0]);
        assert_eq!(&output[15..18], &[7.0, 8.0, 0.0]);
    }
}
