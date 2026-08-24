//! Composable image augmentation pipeline.
//!
//! Implements `TransformerProtocol` (Tensor → Tensor) applying a configurable
//! sequence of augmentation transforms with independent random decisions per
//! transform and seed-based reproducibility.

use crate::error::PhiMlError;
use crate::pipeline::TransformerProtocol;

// ─── Lightweight Tensor type for augmentation ───────────────────────────────

/// Lightweight tensor type for the augmentation pipeline.
///
/// Holds image data as `f32` values with shape metadata. This avoids a hard
/// dependency on the `training` feature-gated Tensor type while providing
/// the same shape-validation semantics needed by the augmentation pipeline.
///
/// Expected formats: CHW `[channels, height, width]` or NCHW `[batch, channels, height, width]`.
#[derive(Debug, Clone, PartialEq)]
pub struct AugmentTensor {
    /// Flat f32 data in row-major order.
    data: Vec<f32>,
    /// Shape dimensions.
    shape: Vec<usize>,
}

impl AugmentTensor {
    /// Create a new tensor with the given data and shape.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InvalidDimensions` if the product of shape dimensions
    /// does not match the data length.
    pub fn new(data: Vec<f32>, shape: Vec<usize>) -> Result<Self, PhiMlError> {
        let expected_len: usize = shape.iter().product();
        if expected_len != data.len() {
            return Err(PhiMlError::InvalidDimensions {
                operation: "AugmentTensor::new".to_string(),
                message: format!(
                    "Shape {:?} expects {} elements but got {}",
                    shape, expected_len, data.len()
                ),
            });
        }
        Ok(Self { data, shape })
    }

    /// Create a tensor filled with zeros.
    pub fn zeros(shape: Vec<usize>) -> Self {
        let len: usize = shape.iter().product();
        Self {
            data: vec![0.0; len],
            shape,
        }
    }

    /// Returns the shape of this tensor.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Returns the raw data.
    pub fn data(&self) -> &[f32] {
        &self.data
    }
}

// ─── Simple xorshift64 PRNG for reproducibility ─────────────────────────────

/// A simple xorshift64 pseudo-random number generator for reproducible augmentation.
#[derive(Debug, Clone)]
struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    fn new(seed: u64) -> Self {
        // Ensure non-zero state
        Self {
            state: if seed == 0 { 0xDEAD_BEEF_CAFE_BABE } else { seed },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Returns a random f64 in [0.0, 1.0).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    /// Returns a random f64 in [min, max).
    fn next_f64_range(&mut self, min: f64, max: f64) -> f64 {
        min + self.next_f64() * (max - min)
    }
}

// ─── AugmentTransform enum ──────────────────────────────────────────────────

/// Individual augmentation transform with configurable parameters.
#[derive(Debug, Clone)]
pub enum AugmentTransform {
    /// Random crop to target spatial dimensions.
    /// If target exceeds input dimensions, zero-padding is applied first.
    RandomCrop {
        target_height: usize,
        target_width: usize,
    },
    /// Random horizontal flip with configurable probability.
    RandomHorizontalFlip { probability: f64 },
    /// Random rotation up to max_angle_degrees in either direction.
    RandomRotation { max_angle_degrees: f64 },
    /// Gaussian blur with configurable kernel size and sigma.
    GaussianBlur { kernel_size: usize, sigma: f64 },
    /// Color jitter adjusting brightness, contrast, and saturation.
    ColorJitter {
        brightness: f64,
        contrast: f64,
        saturation: f64,
    },
    /// Random scale between min_scale and max_scale.
    RandomScale { min_scale: f64, max_scale: f64 },
}

// ─── AugmentationPipeline ───────────────────────────────────────────────────

/// Composable image augmentation pipeline that applies a sequence of transforms.
///
/// Each transform is applied independently with its own random decision.
/// Supports seed-based reproducibility — same seed produces identical results.
///
/// Input tensor is expected to be in CHW format: `[channels, height, width]`
/// or NCHW format: `[batch, channels, height, width]`.
#[derive(Debug, Clone)]
pub struct AugmentationPipeline {
    transforms: Vec<AugmentTransform>,
    seed: Option<u64>,
}

impl AugmentationPipeline {
    /// Create a new augmentation pipeline with the given transforms.
    pub fn new(transforms: Vec<AugmentTransform>) -> Self {
        Self {
            transforms,
            seed: None,
        }
    }

    /// Set a random seed for reproducible augmentation sequences.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }
}

impl TransformerProtocol for AugmentationPipeline {
    type Input = AugmentTensor;
    type Output = AugmentTensor;

    fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
        // Parse shape: support CHW (rank 3) or NCHW (rank 4)
        let shape = input.shape().to_vec();
        let (channels, height, width) = match shape.len() {
            3 => (shape[0], shape[1], shape[2]),
            4 => (shape[1], shape[2], shape[3]),
            _ => {
                return Err(PhiMlError::InvalidDimensions {
                    operation: "AugmentationPipeline::transform".to_string(),
                    message: format!(
                        "Expected 3D (CHW) or 4D (NCHW) tensor, got rank {}",
                        shape.len()
                    ),
                });
            }
        };

        // Initialize PRNG with seed or default
        let seed = self.seed.unwrap_or(0x1234_5678_9ABC_DEF0);
        let mut rng = Xorshift64::new(seed);

        // Work with the data as CHW (flatten batch if present)
        let mut data = input.data().to_vec();
        let mut cur_h = height;
        let mut cur_w = width;

        // Apply each transform sequentially
        for transform in &self.transforms {
            match transform {
                AugmentTransform::RandomCrop {
                    target_height,
                    target_width,
                } => {
                    let th = *target_height;
                    let tw = *target_width;
                    data = apply_random_crop(
                        &data, channels, cur_h, cur_w, th, tw, &mut rng,
                    );
                    cur_h = th;
                    cur_w = tw;
                }
                AugmentTransform::RandomHorizontalFlip { probability } => {
                    if rng.next_f64() < *probability {
                        data = apply_horizontal_flip(&data, channels, cur_h, cur_w);
                    }
                }
                AugmentTransform::RandomRotation { max_angle_degrees } => {
                    let angle = rng.next_f64_range(-*max_angle_degrees, *max_angle_degrees);
                    data = apply_rotation(&data, channels, cur_h, cur_w, angle);
                }
                AugmentTransform::GaussianBlur { kernel_size, sigma } => {
                    data = apply_gaussian_blur(
                        &data, channels, cur_h, cur_w, *kernel_size, *sigma,
                    );
                }
                AugmentTransform::ColorJitter {
                    brightness,
                    contrast,
                    saturation,
                } => {
                    data = apply_color_jitter(
                        &data, channels, cur_h, cur_w, *brightness, *contrast,
                        *saturation, &mut rng,
                    );
                }
                AugmentTransform::RandomScale {
                    min_scale,
                    max_scale,
                } => {
                    let scale = rng.next_f64_range(*min_scale, *max_scale);
                    let new_h = ((cur_h as f64) * scale).round() as usize;
                    let new_w = ((cur_w as f64) * scale).round() as usize;
                    let new_h = new_h.max(1);
                    let new_w = new_w.max(1);
                    data = apply_resize(&data, channels, cur_h, cur_w, new_h, new_w);
                    cur_h = new_h;
                    cur_w = new_w;
                }
            }
        }

        // Build output tensor with updated shape
        let out_shape = match shape.len() {
            3 => vec![channels, cur_h, cur_w],
            4 => vec![shape[0], channels, cur_h, cur_w],
            _ => unreachable!(),
        };

        AugmentTensor::new(data, out_shape)
    }
}

// ─── Transform implementations ──────────────────────────────────────────────

/// Apply random crop with zero-padding for oversized crops.
/// Data layout: CHW (channels * height * width).
fn apply_random_crop(
    data: &[f32],
    channels: usize,
    h: usize,
    w: usize,
    target_h: usize,
    target_w: usize,
    rng: &mut Xorshift64,
) -> Vec<f32> {
    // If target exceeds input, zero-pad first
    let (padded, pad_h, pad_w) = if target_h > h || target_w > w {
        let new_h = h.max(target_h);
        let new_w = w.max(target_w);
        let mut padded = vec![0.0f32; channels * new_h * new_w];
        // Center the original data in the padded buffer
        let offset_h = (new_h - h) / 2;
        let offset_w = (new_w - w) / 2;
        for c in 0..channels {
            for row in 0..h {
                for col in 0..w {
                    let src_idx = c * h * w + row * w + col;
                    let dst_idx =
                        c * new_h * new_w + (row + offset_h) * new_w + (col + offset_w);
                    padded[dst_idx] = data[src_idx];
                }
            }
        }
        (padded, new_h, new_w)
    } else {
        (data.to_vec(), h, w)
    };

    // Random crop offset
    let max_y = pad_h - target_h;
    let max_x = pad_w - target_w;
    let offset_y = if max_y > 0 {
        (rng.next_u64() as usize) % (max_y + 1)
    } else {
        0
    };
    let offset_x = if max_x > 0 {
        (rng.next_u64() as usize) % (max_x + 1)
    } else {
        0
    };

    // Extract crop
    let mut output = vec![0.0f32; channels * target_h * target_w];
    for c in 0..channels {
        for row in 0..target_h {
            for col in 0..target_w {
                let src_idx =
                    c * pad_h * pad_w + (row + offset_y) * pad_w + (col + offset_x);
                let dst_idx = c * target_h * target_w + row * target_w + col;
                output[dst_idx] = padded[src_idx];
            }
        }
    }
    output
}

/// Apply horizontal flip to CHW data.
fn apply_horizontal_flip(data: &[f32], channels: usize, h: usize, w: usize) -> Vec<f32> {
    let mut output = vec![0.0f32; channels * h * w];
    for c in 0..channels {
        for row in 0..h {
            for col in 0..w {
                let src_idx = c * h * w + row * w + col;
                let dst_idx = c * h * w + row * w + (w - 1 - col);
                output[dst_idx] = data[src_idx];
            }
        }
    }
    output
}

/// Apply rotation by angle (degrees) using nearest-neighbor sampling.
/// Rotates around the center of the image, filling out-of-bounds with 0.
fn apply_rotation(
    data: &[f32],
    channels: usize,
    h: usize,
    w: usize,
    angle_degrees: f64,
) -> Vec<f32> {
    let angle_rad = angle_degrees * std::f64::consts::PI / 180.0;
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;

    let mut output = vec![0.0f32; channels * h * w];
    for c in 0..channels {
        for row in 0..h {
            for col in 0..w {
                // Map output pixel back to input (inverse rotation)
                let dx = col as f64 - cx;
                let dy = row as f64 - cy;
                let src_x = dx * cos_a + dy * sin_a + cx;
                let src_y = -dx * sin_a + dy * cos_a + cy;

                let sx = src_x.round() as isize;
                let sy = src_y.round() as isize;

                let val = if sx >= 0
                    && sx < w as isize
                    && sy >= 0
                    && sy < h as isize
                {
                    data[c * h * w + sy as usize * w + sx as usize]
                } else {
                    0.0
                };
                output[c * h * w + row * w + col] = val;
            }
        }
    }
    output
}

/// Apply Gaussian blur using a separable 1D kernel.
fn apply_gaussian_blur(
    data: &[f32],
    channels: usize,
    h: usize,
    w: usize,
    kernel_size: usize,
    sigma: f64,
) -> Vec<f32> {
    // Build 1D Gaussian kernel
    let ks = if kernel_size % 2 == 0 {
        kernel_size + 1
    } else {
        kernel_size
    };
    let half = (ks / 2) as isize;
    let mut kernel = vec![0.0f64; ks];
    let mut sum = 0.0f64;
    for i in 0..ks {
        let x = (i as isize - half) as f64;
        let val = (-x * x / (2.0 * sigma * sigma)).exp();
        kernel[i] = val;
        sum += val;
    }
    // Normalize
    for v in kernel.iter_mut() {
        *v /= sum;
    }

    // Horizontal pass
    let mut temp = vec![0.0f32; channels * h * w];
    for c in 0..channels {
        for row in 0..h {
            for col in 0..w {
                let mut acc = 0.0f64;
                for k in 0..ks {
                    let src_col = col as isize + (k as isize - half);
                    let sc = src_col.clamp(0, w as isize - 1) as usize;
                    acc += data[c * h * w + row * w + sc] as f64 * kernel[k];
                }
                temp[c * h * w + row * w + col] = acc as f32;
            }
        }
    }

    // Vertical pass
    let mut output = vec![0.0f32; channels * h * w];
    for c in 0..channels {
        for row in 0..h {
            for col in 0..w {
                let mut acc = 0.0f64;
                for k in 0..ks {
                    let src_row = row as isize + (k as isize - half);
                    let sr = src_row.clamp(0, h as isize - 1) as usize;
                    acc += temp[c * h * w + sr * w + col] as f64 * kernel[k];
                }
                output[c * h * w + row * w + col] = acc as f32;
            }
        }
    }
    output
}

/// Apply color jitter (brightness, contrast, saturation adjustments).
/// Operates per-channel for brightness/contrast; saturation requires >= 3 channels.
fn apply_color_jitter(
    data: &[f32],
    channels: usize,
    h: usize,
    w: usize,
    brightness: f64,
    contrast: f64,
    saturation: f64,
    rng: &mut Xorshift64,
) -> Vec<f32> {
    let mut output = data.to_vec();
    let pixels = h * w;

    // Brightness: add random offset in [-brightness, +brightness]
    let b_factor = rng.next_f64_range(-brightness, brightness) as f32;
    for val in output.iter_mut() {
        *val += b_factor;
    }

    // Contrast: scale around per-channel mean
    let c_factor = 1.0 + rng.next_f64_range(-contrast, contrast) as f32;
    for c in 0..channels {
        let offset = c * pixels;
        let mean: f32 =
            output[offset..offset + pixels].iter().sum::<f32>() / pixels as f32;
        for i in 0..pixels {
            output[offset + i] = (output[offset + i] - mean) * c_factor + mean;
        }
    }

    // Saturation: blend toward grayscale (only if >= 3 channels)
    if channels >= 3 {
        let s_factor = 1.0 + rng.next_f64_range(-saturation, saturation) as f32;
        for px in 0..pixels {
            // Compute luminance from first 3 channels
            let r = output[0 * pixels + px];
            let g = output[1 * pixels + px];
            let b = output[2 * pixels + px];
            let gray = 0.299 * r + 0.587 * g + 0.114 * b;
            // Blend each of the first 3 channels toward gray
            output[0 * pixels + px] = gray + (r - gray) * s_factor;
            output[1 * pixels + px] = gray + (g - gray) * s_factor;
            output[2 * pixels + px] = gray + (b - gray) * s_factor;
        }
    }

    // Clamp to avoid extreme values while keeping finite
    for val in output.iter_mut() {
        if !val.is_finite() {
            *val = 0.0;
        }
    }

    output
}

/// Resize CHW data using bilinear interpolation.
fn apply_resize(
    data: &[f32],
    channels: usize,
    src_h: usize,
    src_w: usize,
    dst_h: usize,
    dst_w: usize,
) -> Vec<f32> {
    let mut output = vec![0.0f32; channels * dst_h * dst_w];
    for c in 0..channels {
        for row in 0..dst_h {
            for col in 0..dst_w {
                // Map destination pixel to source coordinates
                let src_y = if dst_h > 1 {
                    row as f64 * (src_h - 1) as f64 / (dst_h - 1) as f64
                } else {
                    0.0
                };
                let src_x = if dst_w > 1 {
                    col as f64 * (src_w - 1) as f64 / (dst_w - 1) as f64
                } else {
                    0.0
                };

                let y0 = src_y.floor() as usize;
                let x0 = src_x.floor() as usize;
                let y1 = (y0 + 1).min(src_h - 1);
                let x1 = (x0 + 1).min(src_w - 1);

                let fy = (src_y - y0 as f64) as f32;
                let fx = (src_x - x0 as f64) as f32;

                let base = c * src_h * src_w;
                let v00 = data[base + y0 * src_w + x0];
                let v01 = data[base + y0 * src_w + x1];
                let v10 = data[base + y1 * src_w + x0];
                let v11 = data[base + y1 * src_w + x1];

                let val = v00 * (1.0 - fx) * (1.0 - fy)
                    + v01 * fx * (1.0 - fy)
                    + v10 * (1.0 - fx) * fy
                    + v11 * fx * fy;

                output[c * dst_h * dst_w + row * dst_w + col] = val;
            }
        }
    }
    output
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to create a simple 3-channel 4x4 image tensor (CHW).
    fn sample_image_3x4x4() -> AugmentTensor {
        let data: Vec<f32> = (0..48).map(|i| i as f32 / 48.0).collect();
        AugmentTensor::new(data, vec![3, 4, 4]).unwrap()
    }

    #[test]
    fn test_empty_pipeline_passthrough() {
        let pipeline = AugmentationPipeline::new(vec![]);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input.clone()).unwrap();
        assert_eq!(output.shape(), input.shape());
        assert_eq!(output.data(), input.data());
    }

    #[test]
    fn test_random_crop_smaller_than_input() {
        let pipeline = AugmentationPipeline::new(vec![AugmentTransform::RandomCrop {
            target_height: 2,
            target_width: 2,
        }])
        .with_seed(42);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input).unwrap();
        assert_eq!(output.shape(), &[3, 2, 2]);
    }

    #[test]
    fn test_random_crop_larger_than_input_zero_pads() {
        let pipeline = AugmentationPipeline::new(vec![AugmentTransform::RandomCrop {
            target_height: 8,
            target_width: 8,
        }])
        .with_seed(42);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input).unwrap();
        assert_eq!(output.shape(), &[3, 8, 8]);
        // Some values should be zero (padding)
        let zeros = output.data().iter().filter(|&&v| v == 0.0).count();
        assert!(zeros > 0);
    }

    #[test]
    fn test_horizontal_flip() {
        let pipeline = AugmentationPipeline::new(vec![
            AugmentTransform::RandomHorizontalFlip { probability: 1.0 },
        ])
        .with_seed(1);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input.clone()).unwrap();
        assert_eq!(output.shape(), input.shape());
        // Verify first channel, first row is reversed
        let w = 4;
        for col in 0..w {
            assert_eq!(
                output.data()[col],
                input.data()[w - 1 - col]
            );
        }
    }

    #[test]
    fn test_no_flip_when_probability_zero() {
        let pipeline = AugmentationPipeline::new(vec![
            AugmentTransform::RandomHorizontalFlip { probability: 0.0 },
        ])
        .with_seed(1);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input.clone()).unwrap();
        assert_eq!(output.data(), input.data());
    }

    #[test]
    fn test_gaussian_blur_preserves_shape() {
        let pipeline = AugmentationPipeline::new(vec![AugmentTransform::GaussianBlur {
            kernel_size: 3,
            sigma: 1.0,
        }]);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input.clone()).unwrap();
        assert_eq!(output.shape(), input.shape());
    }

    #[test]
    fn test_color_jitter_preserves_shape() {
        let pipeline = AugmentationPipeline::new(vec![AugmentTransform::ColorJitter {
            brightness: 0.2,
            contrast: 0.2,
            saturation: 0.2,
        }])
        .with_seed(99);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input.clone()).unwrap();
        assert_eq!(output.shape(), input.shape());
        // All values should be finite
        assert!(output.data().iter().all(|v| v.is_finite()));
    }

    #[test]
    fn test_random_scale() {
        let pipeline = AugmentationPipeline::new(vec![AugmentTransform::RandomScale {
            min_scale: 0.5,
            max_scale: 2.0,
        }])
        .with_seed(7);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input).unwrap();
        // Channel count preserved
        assert_eq!(output.shape()[0], 3);
        // Spatial dims changed
        assert!(output.shape()[1] >= 2 && output.shape()[1] <= 8);
        assert!(output.shape()[2] >= 2 && output.shape()[2] <= 8);
    }

    #[test]
    fn test_rotation_preserves_shape() {
        let pipeline = AugmentationPipeline::new(vec![
            AugmentTransform::RandomRotation { max_angle_degrees: 30.0 },
        ])
        .with_seed(42);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input.clone()).unwrap();
        assert_eq!(output.shape(), input.shape());
    }

    #[test]
    fn test_seed_reproducibility() {
        let transforms = vec![
            AugmentTransform::RandomHorizontalFlip { probability: 0.5 },
            AugmentTransform::RandomCrop {
                target_height: 3,
                target_width: 3,
            },
            AugmentTransform::ColorJitter {
                brightness: 0.1,
                contrast: 0.1,
                saturation: 0.1,
            },
        ];
        let pipeline = AugmentationPipeline::new(transforms.clone()).with_seed(123);
        let input = sample_image_3x4x4();
        let out1 = pipeline.transform(input.clone()).unwrap();
        let out2 = pipeline.transform(input).unwrap();
        assert_eq!(out1.data(), out2.data());
        assert_eq!(out1.shape(), out2.shape());
    }

    #[test]
    fn test_channel_preservation_multiple_transforms() {
        let pipeline = AugmentationPipeline::new(vec![
            AugmentTransform::RandomHorizontalFlip { probability: 1.0 },
            AugmentTransform::GaussianBlur { kernel_size: 3, sigma: 0.5 },
            AugmentTransform::RandomRotation { max_angle_degrees: 15.0 },
        ])
        .with_seed(55);
        let input = sample_image_3x4x4();
        let output = pipeline.transform(input).unwrap();
        // Channel count must be preserved
        assert_eq!(output.shape()[0], 3);
    }

    #[test]
    fn test_invalid_rank_returns_error() {
        let pipeline = AugmentationPipeline::new(vec![]);
        let input = AugmentTensor::new(vec![1.0, 2.0], vec![2]).unwrap();
        let result = pipeline.transform(input);
        assert!(result.is_err());
    }
}
