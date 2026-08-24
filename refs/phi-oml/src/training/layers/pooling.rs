//! MLCompute pooling layer supporting max, average, and L2 pooling.
//!
//! Implements forward and backward passes for 2D spatial pooling operations
//! with configurable kernel size, stride, and padding.

use crate::error::PhiMlError;
use crate::training::tensor::check_nan_inf;

/// Pooling operation type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PoolingType {
    /// Max pooling: selects the maximum value in each window.
    Max,
    /// Average pooling: computes the mean of values in each window.
    Average,
    /// L2 pooling: computes the L2 norm (sqrt of sum of squares) in each window.
    L2,
}

/// Configuration descriptor for a pooling layer.
#[derive(Debug, Clone, PartialEq)]
pub struct MLCPoolingDescriptor {
    /// Kernel size as (height, width).
    pub kernel_size: (usize, usize),
    /// Stride as (height, width).
    pub stride: (usize, usize),
    /// Padding as (height, width) applied symmetrically.
    pub padding: (usize, usize),
    /// The type of pooling operation.
    pub pooling_type: PoolingType,
}

/// A 2D pooling layer operating on tensors of shape (batch, channels, height, width).
#[derive(Debug, Clone)]
pub struct MLCPoolingLayer {
    descriptor: MLCPoolingDescriptor,
}

impl MLCPoolingLayer {
    /// Create a new pooling layer with the given descriptor.
    pub fn new(descriptor: MLCPoolingDescriptor) -> Self {
        Self { descriptor }
    }

    /// Compute the output spatial dimensions given an input shape.
    ///
    /// Input shape: (batch, channels, height, width)
    /// Output shape: (batch, channels, out_h, out_w) where:
    ///   out_h = floor((height + 2*padding_h - kernel_h) / stride_h) + 1
    ///   out_w = floor((width + 2*padding_w - kernel_w) / stride_w) + 1
    pub fn output_shape(&self, input_shape: (usize, usize, usize, usize)) -> (usize, usize, usize, usize) {
        let (batch, channels, height, width) = input_shape;
        let (kernel_h, kernel_w) = self.descriptor.kernel_size;
        let (stride_h, stride_w) = self.descriptor.stride;
        let (pad_h, pad_w) = self.descriptor.padding;

        let out_h = (height + 2 * pad_h - kernel_h) / stride_h + 1;
        let out_w = (width + 2 * pad_w - kernel_w) / stride_w + 1;

        (batch, channels, out_h, out_w)
    }

    /// Execute the forward pass of the pooling layer.
    ///
    /// # Arguments
    /// * `input` - Flat f64 slice representing the input tensor
    /// * `input_shape` - Shape as (batch, channels, height, width)
    ///
    /// # Returns
    /// A Vec<f64> containing the pooled output in row-major order.
    ///
    /// # Errors
    /// Returns `PhiMlError::Runtime` if the input length doesn't match the shape
    /// or if NaN/Inf values are produced.
    pub fn forward(&self, input: &[f64], input_shape: (usize, usize, usize, usize)) -> Result<Vec<f64>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let expected_len = batch * channels * height * width;
        if input.len() != expected_len {
            return Err(PhiMlError::Runtime {
                operation: "MLCPoolingLayer::forward".to_string(),
                cause: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(), input_shape, expected_len
                ),
            });
        }

        let (kernel_h, kernel_w) = self.descriptor.kernel_size;
        let (stride_h, stride_w) = self.descriptor.stride;
        let (pad_h, pad_w) = self.descriptor.padding;
        let (_, _, out_h, out_w) = self.output_shape(input_shape);

        let mut output = vec![0.0f64; batch * channels * out_h * out_w];

        for b in 0..batch {
            for c in 0..channels {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let out_idx = b * channels * out_h * out_w
                            + c * out_h * out_w
                            + oh * out_w
                            + ow;

                        match self.descriptor.pooling_type {
                            PoolingType::Max => {
                                let mut max_val = f64::NEG_INFINITY;
                                for kh in 0..kernel_h {
                                    for kw in 0..kernel_w {
                                        let ih = oh * stride_h + kh;
                                        let iw = ow * stride_w + kw;
                                        let val = self.get_padded_value(
                                            input, b, c, ih, iw, height, width, pad_h, pad_w, channels,
                                        );
                                        if val > max_val {
                                            max_val = val;
                                        }
                                    }
                                }
                                output[out_idx] = max_val;
                            }
                            PoolingType::Average => {
                                let mut sum = 0.0f64;
                                let count = (kernel_h * kernel_w) as f64;
                                for kh in 0..kernel_h {
                                    for kw in 0..kernel_w {
                                        let ih = oh * stride_h + kh;
                                        let iw = ow * stride_w + kw;
                                        let val = self.get_padded_value(
                                            input, b, c, ih, iw, height, width, pad_h, pad_w, channels,
                                        );
                                        sum += val;
                                    }
                                }
                                output[out_idx] = sum / count;
                            }
                            PoolingType::L2 => {
                                let mut sum_sq = 0.0f64;
                                for kh in 0..kernel_h {
                                    for kw in 0..kernel_w {
                                        let ih = oh * stride_h + kh;
                                        let iw = ow * stride_w + kw;
                                        let val = self.get_padded_value(
                                            input, b, c, ih, iw, height, width, pad_h, pad_w, channels,
                                        );
                                        sum_sq += val * val;
                                    }
                                }
                                output[out_idx] = sum_sq.sqrt();
                            }
                        }
                    }
                }
            }
        }

        // Check for NaN/Inf in output (convert to f32 for the check utility)
        let output_f32: Vec<f32> = output.iter().map(|&v| v as f32).collect();
        check_nan_inf(&output_f32, "MLCPoolingLayer::forward")?;

        Ok(output)
    }

    /// Execute the backward pass of the pooling layer, computing input gradients.
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of the loss with respect to the layer output
    /// * `input` - The original input to the forward pass (needed for max/L2 routing)
    /// * `input_shape` - Shape as (batch, channels, height, width)
    /// * `output_shape` - Shape as (batch, channels, out_h, out_w)
    ///
    /// # Returns
    /// A Vec<f64> containing the gradient with respect to the input.
    pub fn backward(
        &self,
        grad_output: &[f64],
        input: &[f64],
        input_shape: (usize, usize, usize, usize),
        output_shape: (usize, usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, channels, height, width) = input_shape;
        let (_, _, out_h, out_w) = output_shape;
        let (kernel_h, kernel_w) = self.descriptor.kernel_size;
        let (stride_h, stride_w) = self.descriptor.stride;
        let (pad_h, pad_w) = self.descriptor.padding;

        let expected_grad_len = batch * channels * out_h * out_w;
        if grad_output.len() != expected_grad_len {
            return Err(PhiMlError::Runtime {
                operation: "MLCPoolingLayer::backward".to_string(),
                cause: format!(
                    "grad_output length {} doesn't match output shape {:?} (expected {})",
                    grad_output.len(), output_shape, expected_grad_len
                ),
            });
        }

        let mut grad_input = vec![0.0f64; batch * channels * height * width];

        for b in 0..batch {
            for c in 0..channels {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let grad_idx = b * channels * out_h * out_w
                            + c * out_h * out_w
                            + oh * out_w
                            + ow;
                        let grad_val = grad_output[grad_idx];

                        match self.descriptor.pooling_type {
                            PoolingType::Max => {
                                // Route gradient to the position of the max element
                                let mut max_val = f64::NEG_INFINITY;
                                let mut max_ih = 0usize;
                                let mut max_iw = 0usize;
                                for kh in 0..kernel_h {
                                    for kw in 0..kernel_w {
                                        let ih = oh * stride_h + kh;
                                        let iw = ow * stride_w + kw;
                                        let val = self.get_padded_value(
                                            input, b, c, ih, iw, height, width, pad_h, pad_w, channels,
                                        );
                                        if val > max_val {
                                            max_val = val;
                                            max_ih = ih;
                                            max_iw = iw;
                                        }
                                    }
                                }
                                // Only accumulate gradient if the max position is within
                                // the actual (non-padded) input region
                                if max_ih >= pad_h && max_ih < height + pad_h
                                    && max_iw >= pad_w && max_iw < width + pad_w
                                {
                                    let real_h = max_ih - pad_h;
                                    let real_w = max_iw - pad_w;
                                    let input_idx = b * channels * height * width
                                        + c * height * width
                                        + real_h * width
                                        + real_w;
                                    grad_input[input_idx] += grad_val;
                                }
                            }
                            PoolingType::Average => {
                                // Distribute gradient equally to all elements in the window
                                let count = (kernel_h * kernel_w) as f64;
                                for kh in 0..kernel_h {
                                    for kw in 0..kernel_w {
                                        let ih = oh * stride_h + kh;
                                        let iw = ow * stride_w + kw;
                                        if ih >= pad_h && ih < height + pad_h
                                            && iw >= pad_w && iw < width + pad_w
                                        {
                                            let real_h = ih - pad_h;
                                            let real_w = iw - pad_w;
                                            let input_idx = b * channels * height * width
                                                + c * height * width
                                                + real_h * width
                                                + real_w;
                                            grad_input[input_idx] += grad_val / count;
                                        }
                                    }
                                }
                            }
                            PoolingType::L2 => {
                                // Chain rule through sqrt(sum of squares):
                                // d/dx_i (sqrt(sum x_j^2)) = x_i / sqrt(sum x_j^2)
                                // grad_input[i] += grad_output * x_i / L2_norm
                                let mut sum_sq = 0.0f64;
                                for kh in 0..kernel_h {
                                    for kw in 0..kernel_w {
                                        let ih = oh * stride_h + kh;
                                        let iw = ow * stride_w + kw;
                                        let val = self.get_padded_value(
                                            input, b, c, ih, iw, height, width, pad_h, pad_w, channels,
                                        );
                                        sum_sq += val * val;
                                    }
                                }
                                let l2_norm = sum_sq.sqrt();
                                if l2_norm > 1e-12 {
                                    for kh in 0..kernel_h {
                                        for kw in 0..kernel_w {
                                            let ih = oh * stride_h + kh;
                                            let iw = ow * stride_w + kw;
                                            if ih >= pad_h && ih < height + pad_h
                                                && iw >= pad_w && iw < width + pad_w
                                            {
                                                let real_h = ih - pad_h;
                                                let real_w = iw - pad_w;
                                                let input_idx = b * channels * height * width
                                                    + c * height * width
                                                    + real_h * width
                                                    + real_w;
                                                let val = input[input_idx];
                                                grad_input[input_idx] += grad_val * val / l2_norm;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(grad_input)
    }

    /// Get a value from the padded input. Returns 0.0 for positions in the padding region.
    #[inline]
    fn get_padded_value(
        &self,
        input: &[f64],
        batch: usize,
        channel: usize,
        padded_h: usize,
        padded_w: usize,
        height: usize,
        width: usize,
        pad_h: usize,
        pad_w: usize,
        channels: usize,
    ) -> f64 {
        if padded_h < pad_h || padded_h >= height + pad_h
            || padded_w < pad_w || padded_w >= width + pad_w
        {
            return 0.0;
        }
        let real_h = padded_h - pad_h;
        let real_w = padded_w - pad_w;
        let idx = batch * channels * height * width
            + channel * height * width
            + real_h * width
            + real_w;
        input[idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_shape_no_padding() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Max,
        });
        // Input: (1, 1, 4, 4) -> Output: (1, 1, 2, 2)
        assert_eq!(layer.output_shape((1, 1, 4, 4)), (1, 1, 2, 2));
    }

    #[test]
    fn test_output_shape_with_padding() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (3, 3),
            stride: (1, 1),
            padding: (1, 1),
            pooling_type: PoolingType::Average,
        });
        // Input: (1, 1, 4, 4) -> floor((4 + 2*1 - 3)/1) + 1 = 4
        assert_eq!(layer.output_shape((1, 1, 4, 4)), (1, 1, 4, 4));
    }

    #[test]
    fn test_output_shape_formula() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (3, 3),
            stride: (2, 2),
            padding: (1, 1),
            pooling_type: PoolingType::Max,
        });
        // Input: (2, 3, 5, 5) -> floor((5 + 2*1 - 3)/2) + 1 = floor(4/2) + 1 = 3
        assert_eq!(layer.output_shape((2, 3, 5, 5)), (2, 3, 3, 3));
    }

    #[test]
    fn test_max_pooling_forward() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Max,
        });
        // Input: 1 batch, 1 channel, 4x4
        #[rustfmt::skip]
        let input: Vec<f64> = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
            13.0, 14.0, 15.0, 16.0,
        ];
        let output = layer.forward(&input, (1, 1, 4, 4)).unwrap();
        // Max in each 2x2 window:
        // [1,2,5,6] -> 6, [3,4,7,8] -> 8
        // [9,10,13,14] -> 14, [11,12,15,16] -> 16
        assert_eq!(output, vec![6.0, 8.0, 14.0, 16.0]);
    }

    #[test]
    fn test_average_pooling_forward() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Average,
        });
        #[rustfmt::skip]
        let input: Vec<f64> = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
            13.0, 14.0, 15.0, 16.0,
        ];
        let output = layer.forward(&input, (1, 1, 4, 4)).unwrap();
        // Average in each 2x2 window:
        // (1+2+5+6)/4 = 3.5, (3+4+7+8)/4 = 5.5
        // (9+10+13+14)/4 = 11.5, (11+12+15+16)/4 = 13.5
        assert_eq!(output, vec![3.5, 5.5, 11.5, 13.5]);
    }

    #[test]
    fn test_l2_pooling_forward() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::L2,
        });
        // Simple case: all ones in a 2x2 window -> sqrt(4) = 2.0
        let input: Vec<f64> = vec![
            1.0, 1.0, 1.0, 1.0,
            1.0, 1.0, 1.0, 1.0,
            1.0, 1.0, 1.0, 1.0,
            1.0, 1.0, 1.0, 1.0,
        ];
        let output = layer.forward(&input, (1, 1, 4, 4)).unwrap();
        for val in &output {
            assert!((val - 2.0).abs() < 1e-10);
        }
    }

    #[test]
    fn test_max_pooling_backward() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Max,
        });
        #[rustfmt::skip]
        let input: Vec<f64> = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
            13.0, 14.0, 15.0, 16.0,
        ];
        let grad_output: Vec<f64> = vec![1.0, 1.0, 1.0, 1.0];
        let grad_input = layer.backward(&grad_output, &input, (1, 1, 4, 4), (1, 1, 2, 2)).unwrap();

        // Gradient routes to max positions: (1,1)=6, (1,3)=8, (3,1)=14, (3,3)=16
        #[rustfmt::skip]
        let expected: Vec<f64> = vec![
            0.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 1.0,
            0.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 1.0,
        ];
        assert_eq!(grad_input, expected);
    }

    #[test]
    fn test_average_pooling_backward() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Average,
        });
        let input: Vec<f64> = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
            13.0, 14.0, 15.0, 16.0,
        ];
        let grad_output: Vec<f64> = vec![4.0, 4.0, 4.0, 4.0];
        let grad_input = layer.backward(&grad_output, &input, (1, 1, 4, 4), (1, 1, 2, 2)).unwrap();

        // Each gradient is distributed equally: 4.0 / 4 = 1.0 to each position
        let expected: Vec<f64> = vec![1.0; 16];
        assert_eq!(grad_input, expected);
    }

    #[test]
    fn test_l2_pooling_backward() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::L2,
        });
        // Input: [3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] in a 4x4
        // First window: [3, 4, 0, 0] -> L2 = sqrt(9+16) = 5
        // grad for x_i = grad_out * x_i / L2_norm
        let mut input = vec![0.0f64; 16];
        input[0] = 3.0;
        input[1] = 4.0;
        let grad_output: Vec<f64> = vec![1.0, 0.0, 0.0, 0.0];
        let grad_input = layer.backward(&grad_output, &input, (1, 1, 4, 4), (1, 1, 2, 2)).unwrap();

        // For first window: grad_input[0] = 1.0 * 3.0 / 5.0 = 0.6
        //                    grad_input[1] = 1.0 * 4.0 / 5.0 = 0.8
        assert!((grad_input[0] - 0.6).abs() < 1e-10);
        assert!((grad_input[1] - 0.8).abs() < 1e-10);
    }

    #[test]
    fn test_forward_with_padding() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (3, 3),
            stride: (1, 1),
            padding: (1, 1),
            pooling_type: PoolingType::Max,
        });
        // Input: 1 batch, 1 channel, 2x2
        let input: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let output = layer.forward(&input, (1, 1, 2, 2)).unwrap();
        // Output shape: floor((2 + 2*1 - 3)/1) + 1 = 2, so (1,1,2,2)
        assert_eq!(output.len(), 4);
        // Top-left window (with padding): max of [0,0,0, 0,1,2, 0,3,4] = 4
        assert_eq!(output[0], 4.0);
    }

    #[test]
    fn test_multi_batch_multi_channel() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Max,
        });
        // 2 batches, 2 channels, 2x2 each
        let input: Vec<f64> = vec![
            // batch 0, channel 0
            1.0, 2.0, 3.0, 4.0,
            // batch 0, channel 1
            5.0, 6.0, 7.0, 8.0,
            // batch 1, channel 0
            9.0, 10.0, 11.0, 12.0,
            // batch 1, channel 1
            13.0, 14.0, 15.0, 16.0,
        ];
        let output = layer.forward(&input, (2, 2, 2, 2)).unwrap();
        // Each 2x2 window produces a single max value
        assert_eq!(output, vec![4.0, 8.0, 12.0, 16.0]);
    }

    #[test]
    fn test_forward_input_length_mismatch() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Max,
        });
        let input: Vec<f64> = vec![1.0, 2.0, 3.0]; // wrong length
        let result = layer.forward(&input, (1, 1, 4, 4));
        assert!(result.is_err());
    }

    #[test]
    fn test_backward_grad_output_length_mismatch() {
        let layer = MLCPoolingLayer::new(MLCPoolingDescriptor {
            kernel_size: (2, 2),
            stride: (2, 2),
            padding: (0, 0),
            pooling_type: PoolingType::Max,
        });
        let input: Vec<f64> = vec![1.0; 16];
        let grad_output: Vec<f64> = vec![1.0, 2.0]; // wrong length for (1,1,2,2) output
        let result = layer.backward(&grad_output, &input, (1, 1, 4, 4), (1, 1, 2, 2));
        assert!(result.is_err());
    }
}
