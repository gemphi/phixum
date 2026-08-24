//! MLCUpsampleLayer — spatial upsampling for 4D tensors.
//!
//! Supports nearest-neighbor and bilinear interpolation modes with a configurable
//! integer scale factor that multiplies spatial dimensions.

use crate::error::PhiMlError;

/// Upsampling interpolation mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UpsampleMode {
    /// Repeat each pixel scale_factor times in each spatial dimension.
    NearestNeighbor,
    /// Interpolate between neighboring pixels using bilinear interpolation.
    Bilinear,
}

/// MLCompute upsampling layer that increases spatial dimensions by an integer factor.
///
/// Input shape: `[batch, channels, height, width]`
/// Output shape: `[batch, channels, height * scale_factor, width * scale_factor]`
#[derive(Debug, Clone)]
pub struct MLCUpsampleLayer {
    /// The interpolation mode.
    pub mode: UpsampleMode,
    /// Integer multiplier for spatial dimensions.
    pub scale_factor: usize,
}

impl MLCUpsampleLayer {
    /// Create a new upsample layer with the specified mode and scale factor.
    ///
    /// # Errors
    /// Returns `PhiMlError::Config` if scale_factor is 0.
    pub fn new(mode: UpsampleMode, scale_factor: usize) -> Result<Self, PhiMlError> {
        if scale_factor == 0 {
            return Err(PhiMlError::Config {
                operation: "MLCUpsampleLayer::new".to_string(),
                message: "scale_factor must be >= 1".to_string(),
            });
        }
        Ok(Self { mode, scale_factor })
    }

    /// Compute the output shape given an input shape.
    ///
    /// Input shape must be `(batch, channels, height, width)`.
    pub fn output_shape(
        &self,
        input_shape: (usize, usize, usize, usize),
    ) -> (usize, usize, usize, usize) {
        let (batch, channels, height, width) = input_shape;
        (
            batch,
            channels,
            height * self.scale_factor,
            width * self.scale_factor,
        )
    }

    /// Execute the forward pass, upsampling the input tensor spatially.
    ///
    /// # Arguments
    /// * `input` - A flat slice of f64 values in row-major order.
    /// * `input_shape` - The shape as `(batch, channels, height, width)`.
    ///
    /// # Returns
    /// A `Vec<f64>` containing the upsampled output in row-major order.
    ///
    /// # Errors
    /// Returns `PhiMlError::InvalidDimensions` if the input length doesn't match the shape.
    pub fn forward(
        &self,
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let expected_len = batch * channels * height * width;

        if input.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLCUpsampleLayer::forward".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(),
                    input_shape,
                    expected_len
                ),
            });
        }

        let out_h = height * self.scale_factor;
        let out_w = width * self.scale_factor;
        let out_len = batch * channels * out_h * out_w;
        let mut output = vec![0.0f64; out_len];

        match self.mode {
            UpsampleMode::NearestNeighbor => {
                self.forward_nearest(input, &mut output, batch, channels, height, width, out_h, out_w);
            }
            UpsampleMode::Bilinear => {
                self.forward_bilinear(input, &mut output, batch, channels, height, width, out_h, out_w);
            }
        }

        Ok(output)
    }

    /// Nearest-neighbor upsampling: repeat each pixel scale_factor times in each direction.
    fn forward_nearest(
        &self,
        input: &[f64],
        output: &mut [f64],
        batch: usize,
        channels: usize,
        height: usize,
        width: usize,
        out_h: usize,
        out_w: usize,
    ) {
        for b in 0..batch {
            for c in 0..channels {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        // Map output pixel to nearest input pixel
                        let ih = oh / self.scale_factor;
                        let iw = ow / self.scale_factor;

                        let in_idx = b * channels * height * width
                            + c * height * width
                            + ih * width
                            + iw;
                        let out_idx = b * channels * out_h * out_w
                            + c * out_h * out_w
                            + oh * out_w
                            + ow;

                        output[out_idx] = input[in_idx];
                    }
                }
            }
        }
    }

    /// Bilinear upsampling: interpolate between neighboring pixels.
    ///
    /// Uses align_corners=false convention: output pixel centers are mapped to
    /// input coordinates using (out_pos + 0.5) * (in_size / out_size) - 0.5.
    fn forward_bilinear(
        &self,
        input: &[f64],
        output: &mut [f64],
        batch: usize,
        channels: usize,
        height: usize,
        width: usize,
        out_h: usize,
        out_w: usize,
    ) {
        let h_ratio = height as f64 / out_h as f64;
        let w_ratio = width as f64 / out_w as f64;

        for b in 0..batch {
            for c in 0..channels {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        // Map output coordinate to input coordinate space
                        let in_y = (oh as f64 + 0.5) * h_ratio - 0.5;
                        let in_x = (ow as f64 + 0.5) * w_ratio - 0.5;

                        // Clamp to valid range
                        let in_y = in_y.max(0.0).min((height - 1) as f64);
                        let in_x = in_x.max(0.0).min((width - 1) as f64);

                        // Get the four surrounding pixels
                        let y0 = in_y.floor() as usize;
                        let x0 = in_x.floor() as usize;
                        let y1 = (y0 + 1).min(height - 1);
                        let x1 = (x0 + 1).min(width - 1);

                        // Interpolation weights
                        let wy = in_y - y0 as f64;
                        let wx = in_x - x0 as f64;

                        let base = b * channels * height * width + c * height * width;
                        let v00 = input[base + y0 * width + x0];
                        let v01 = input[base + y0 * width + x1];
                        let v10 = input[base + y1 * width + x0];
                        let v11 = input[base + y1 * width + x1];

                        // Bilinear interpolation
                        let value = v00 * (1.0 - wy) * (1.0 - wx)
                            + v01 * (1.0 - wy) * wx
                            + v10 * wy * (1.0 - wx)
                            + v11 * wy * wx;

                        let out_idx = b * channels * out_h * out_w
                            + c * out_h * out_w
                            + oh * out_w
                            + ow;
                        output[out_idx] = value;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nearest_neighbor_scale2() {
        // 1x1x2x2 input
        let input = vec![1.0, 2.0, 3.0, 4.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 2).unwrap();

        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        let (_, _, out_h, out_w) = layer.output_shape((1, 1, 2, 2));
        assert_eq!(out_h, 4);
        assert_eq!(out_w, 4);
        assert_eq!(output.len(), 16);

        // Each pixel repeated 2x2
        let expected = vec![
            1.0, 1.0, 2.0, 2.0,
            1.0, 1.0, 2.0, 2.0,
            3.0, 3.0, 4.0, 4.0,
            3.0, 3.0, 4.0, 4.0,
        ];
        assert_eq!(output, expected);
    }

    #[test]
    fn test_nearest_neighbor_scale3() {
        // 1x1x1x2 input
        let input = vec![1.0, 2.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 3).unwrap();

        let output = layer.forward(&input, (1, 1, 1, 2)).unwrap();
        let (_, _, out_h, out_w) = layer.output_shape((1, 1, 1, 2));
        assert_eq!(out_h, 3);
        assert_eq!(out_w, 6);

        // Row repeated 3 times, each pixel repeated 3 times horizontally
        let expected = vec![
            1.0, 1.0, 1.0, 2.0, 2.0, 2.0,
            1.0, 1.0, 1.0, 2.0, 2.0, 2.0,
            1.0, 1.0, 1.0, 2.0, 2.0, 2.0,
        ];
        assert_eq!(output, expected);
    }

    #[test]
    fn test_bilinear_scale2() {
        // 1x1x2x2 input with uniform value — bilinear should preserve it
        let input = vec![5.0, 5.0, 5.0, 5.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::Bilinear, 2).unwrap();

        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        assert_eq!(output.len(), 16);

        // All values should be 5.0 for uniform input
        for val in &output {
            assert!((*val - 5.0).abs() < 1e-10);
        }
    }

    #[test]
    fn test_bilinear_interpolation_values() {
        // 1x1x2x2 input with gradient
        let input = vec![0.0, 1.0, 0.0, 1.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::Bilinear, 2).unwrap();

        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        assert_eq!(output.len(), 16);

        // All output values should be in [0.0, 1.0] range
        for val in &output {
            assert!(*val >= 0.0 - 1e-10 && *val <= 1.0 + 1e-10);
        }
    }

    #[test]
    fn test_output_shape() {
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 4).unwrap();
        let shape = layer.output_shape((2, 3, 8, 10));
        assert_eq!(shape, (2, 3, 32, 40));
    }

    #[test]
    fn test_scale_factor_1_is_identity() {
        let input = vec![1.0, 2.0, 3.0, 4.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 1).unwrap();

        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        assert_eq!(output, input);
    }

    #[test]
    fn test_scale_factor_0_errors() {
        let result = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 0);
        assert!(result.is_err());
    }

    #[test]
    fn test_input_length_mismatch() {
        let input = vec![1.0, 2.0, 3.0]; // wrong length for 1x1x2x2
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 2).unwrap();
        let result = layer.forward(&input, (1, 1, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_batched_upsample() {
        // 2x1x1x1 input (2 batches, 1 channel, 1x1 spatial)
        let input = vec![3.0, 7.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 2).unwrap();

        let output = layer.forward(&input, (2, 1, 1, 1)).unwrap();
        let (b, c, h, w) = layer.output_shape((2, 1, 1, 1));
        assert_eq!((b, c, h, w), (2, 1, 2, 2));

        // First batch: all 3.0
        assert_eq!(&output[0..4], &[3.0, 3.0, 3.0, 3.0]);
        // Second batch: all 7.0
        assert_eq!(&output[4..8], &[7.0, 7.0, 7.0, 7.0]);
    }

    #[test]
    fn test_multichannel_upsample() {
        // 1x2x1x2 input (1 batch, 2 channels, 1x2 spatial)
        let input = vec![1.0, 2.0, 3.0, 4.0];
        let layer = MLCUpsampleLayer::new(UpsampleMode::NearestNeighbor, 2).unwrap();

        let output = layer.forward(&input, (1, 2, 1, 2)).unwrap();
        let (_, _, out_h, out_w) = layer.output_shape((1, 2, 1, 2));
        assert_eq!(out_h, 2);
        assert_eq!(out_w, 4);
        assert_eq!(output.len(), 2 * 2 * 4); // 2 channels * 2h * 4w = 16

        // Channel 0: [1, 2] -> [[1,1,2,2],[1,1,2,2]]
        assert_eq!(&output[0..4], &[1.0, 1.0, 2.0, 2.0]);
        assert_eq!(&output[4..8], &[1.0, 1.0, 2.0, 2.0]);
        // Channel 1: [3, 4] -> [[3,3,4,4],[3,3,4,4]]
        assert_eq!(&output[8..12], &[3.0, 3.0, 4.0, 4.0]);
        assert_eq!(&output[12..16], &[3.0, 3.0, 4.0, 4.0]);
    }
}
