//! Neural style transfer with multi-layer convolutional feature extraction.
//!
//! Uses a 3-layer deterministic filter bank (Gabor/edge filters) to extract
//! hierarchical features (3→16→32→64 channels), then optimizes via Gram matrix
//! style loss at all layers + content loss at the middle layer.

use crate::error::PhiMlError;

/// Configuration for neural style transfer.
#[derive(Debug, Clone)]
pub struct StyleTransferConfig {
    pub style_weight: f64,
    pub content_weight: f64,
    pub iterations: usize,
    pub learning_rate: f64,
}

impl Default for StyleTransferConfig {
    fn default() -> Self {
        Self { style_weight: 1e6, content_weight: 1.0, iterations: 300, learning_rate: 0.01 }
    }
}

/// Neural style transfer model with multi-layer conv feature extraction.
#[derive(Debug, Clone)]
pub struct MLStyleTransfer {
    config: StyleTransferConfig,
}

impl MLStyleTransfer {
    pub fn new(config: StyleTransferConfig) -> Self { Self { config } }
    pub fn config(&self) -> &StyleTransferConfig { &self.config }

    pub fn transfer(
        &self, style_image: &[f64], content_image: &[f64], shape: (usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (height, width, channels) = shape;
        if channels < 3 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLStyleTransfer::transfer".into(),
                message: format!("RGB required (>=3 channels), got {}", channels),
            });
        }
        let expected_len = height * width * channels;
        if content_image.len() != expected_len {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLStyleTransfer::transfer".into(),
                message: format!("Content length {} != expected {}", content_image.len(), expected_len),
            });
        }
        if style_image.len() < 3 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLStyleTransfer::transfer".into(),
                message: format!("Style image too small ({} values)", style_image.len()),
            });
        }

        let filters = build_filter_bank();
        // Resize style to content dimensions, then extract features
        let style_rgb = resize_to_planar(style_image, channels, height, width);
        let style_feats = extract_all_layers(&style_rgb, height, width, &filters);
        let style_grams: Vec<Vec<Vec<f64>>> = style_feats.iter()
            .map(|lf| gram_matrix(&lf.data, lf.channels, lf.h * lf.w)).collect();

        // Extract content target (layer 1 features)
        let content_rgb = to_rgb_planar(content_image, channels);
        let content_feats = extract_all_layers(&content_rgb, height, width, &filters);
        let content_target = content_feats[1].data.clone(); // middle layer

        let mut output = content_image.to_vec();
        let layer_weights = [1.0, 2.0, 4.0];

        for _iter in 0..self.config.iterations {
            let out_rgb = to_rgb_planar(&output, channels);
            let out_feats = extract_all_layers(&out_rgb, height, width, &filters);

            // Compute gradient in pixel space via chain rule through conv layers
            let mut pixel_grad = vec![0.0; expected_len];

            // Style loss gradient at each layer
            for (li, (lf, sg)) in out_feats.iter().zip(style_grams.iter()).enumerate() {
                let out_gram = gram_matrix(&lf.data, lf.channels, lf.h * lf.w);
                let feat_grad = style_gram_gradient(&lf.data, &out_gram, sg, lf.channels, lf.h * lf.w);
                let rgb_grad = backprop_to_rgb(&feat_grad, lf, li, height, width, &filters);
                let w = self.config.style_weight * layer_weights[li] * self.config.learning_rate;
                for i in 0..pixel_grad.len().min(rgb_grad.len()) {
                    pixel_grad[i] += w * rgb_grad[i];
                }
            }

            // Content loss gradient (from layer 1)
            let cl = &out_feats[1];
            let n = cl.data.len() as f64;
            let content_scale = self.config.content_weight * self.config.learning_rate * 2.0 / n.max(1.0);
            let content_feat_grad: Vec<f64> = cl.data.iter().zip(content_target.iter())
                .map(|(o, t)| content_scale * (o - t)).collect();
            let content_rgb_grad = backprop_to_rgb(&content_feat_grad, cl, 1, height, width, &filters);
            for i in 0..pixel_grad.len().min(content_rgb_grad.len()) {
                pixel_grad[i] += content_rgb_grad[i];
            }

            for i in 0..output.len() {
                output[i] -= pixel_grad[i];
                output[i] = output[i].clamp(0.0, 1.0);
            }
        }
        Ok(output)
    }
}

// ─── Data structures ────────────────────────────────────────────────────────

struct LayerFeatures { data: Vec<f64>, channels: usize, h: usize, w: usize }

pub(crate) struct FilterBank {
    // layer 0: 3→16, layer 1: 16→32, layer 2: 32→64
    pub(crate) layers: Vec<LayerFilters>,
}

pub(crate) struct LayerFilters {
    pub(crate) weights: Vec<f64>, // [out_ch, in_ch, 3, 3]
    pub(crate) in_ch: usize,
    pub(crate) out_ch: usize,
}

// ─── Filter bank construction (Gabor + edge + color filters) ────────────────

pub(crate) fn build_filter_bank() -> FilterBank {
    FilterBank {
        layers: vec![
            build_layer_filters(3, 16, 0),
            build_layer_filters(16, 32, 1),
            build_layer_filters(32, 64, 2),
        ],
    }
}

fn build_layer_filters(in_ch: usize, out_ch: usize, layer_idx: usize) -> LayerFilters {
    let size = out_ch * in_ch * 9;
    let mut weights = vec![0.0; size];
    let pi = std::f64::consts::PI;

    for oc in 0..out_ch {
        let angle = (oc as f64 / out_ch as f64) * pi; // spread orientations
        let freq = 0.5 + (layer_idx as f64) * 0.3 + (oc % 4) as f64 * 0.2;
        let sigma = 1.0 + (oc % 3) as f64 * 0.5;

        for ic in 0..in_ch {
            let base = (oc * in_ch + ic) * 9;
            // Gabor-like 3x3 kernel
            for ky in 0..3 {
                for kx in 0..3 {
                    let y = ky as f64 - 1.0;
                    let x = kx as f64 - 1.0;
                    let xr = x * angle.cos() + y * angle.sin();
                    let yr = -x * angle.sin() + y * angle.cos();
                    let gauss = (-(xr * xr + yr * yr) / (2.0 * sigma * sigma)).exp();
                    let sinusoid = (2.0 * pi * freq * xr).cos();
                    let w = gauss * sinusoid / (in_ch as f64).sqrt();
                    // Add input-channel selectivity
                    let ic_weight = if ic % out_ch == oc % in_ch { 1.0 } else { 0.3 };
                    weights[base + ky * 3 + kx] = w * ic_weight * 0.5;
                }
            }
        }
    }
    LayerFilters { weights, in_ch, out_ch }
}

// ─── Forward pass: conv + ReLU + pool ───────────────────────────────────────

fn extract_all_layers(rgb: &[f64], h: usize, w: usize, filters: &FilterBank) -> Vec<LayerFeatures> {
    let mut results = Vec::new();
    let mut input = rgb.to_vec();
    let mut cur_h = h;
    let mut cur_w = w;
    let mut cur_ch = 3;

    for lf in &filters.layers {
        let conv_out = conv3x3_relu(&input, cur_ch, cur_h, cur_w, lf);
        results.push(LayerFeatures {
            data: conv_out.clone(), channels: lf.out_ch, h: cur_h, w: cur_w,
        });
        // Average pool 2x2 for next layer (except last)
        if results.len() < filters.layers.len() {
            let (pooled, ph, pw) = avg_pool2x2(&conv_out, lf.out_ch, cur_h, cur_w);
            input = pooled;
            cur_h = ph;
            cur_w = pw;
        } else {
            input = conv_out;
        }
        cur_ch = lf.out_ch;
    }
    results
}

fn conv3x3_relu(input: &[f64], in_ch: usize, h: usize, w: usize, lf: &LayerFilters) -> Vec<f64> {
    let out_size = lf.out_ch * h * w;
    let mut output = vec![0.0; out_size];

    for oc in 0..lf.out_ch {
        for y in 0..h {
            for x in 0..w {
                let mut sum = 0.0;
                for ic in 0..in_ch {
                    let base = (oc * in_ch + ic) * 9;
                    for ky in 0..3 {
                        for kx in 0..3 {
                            let sy = (y as isize + ky as isize - 1).clamp(0, h as isize - 1) as usize;
                            let sx = (x as isize + kx as isize - 1).clamp(0, w as isize - 1) as usize;
                            sum += input[ic * h * w + sy * w + sx] * lf.weights[base + ky * 3 + kx];
                        }
                    }
                }
                // ReLU
                output[oc * h * w + y * w + x] = sum.max(0.0);
            }
        }
    }
    output
}

fn avg_pool2x2(input: &[f64], ch: usize, h: usize, w: usize) -> (Vec<f64>, usize, usize) {
    let oh = h / 2; let ow = w / 2;
    if oh == 0 || ow == 0 { return (input.to_vec(), h, w); }
    let mut out = vec![0.0; ch * oh * ow];
    for c in 0..ch {
        for y in 0..oh {
            for x in 0..ow {
                let mut s = 0.0;
                for dy in 0..2 { for dx in 0..2 {
                    s += input[c * h * w + (y*2+dy) * w + (x*2+dx)];
                }}
                out[c * oh * ow + y * ow + x] = s * 0.25;
            }
        }
    }
    (out, oh, ow)
}

// ─── Gram matrix and gradient computation ───────────────────────────────────

fn gram_matrix(features: &[f64], channels: usize, spatial: usize) -> Vec<Vec<f64>> {
    let mut gram = vec![vec![0.0; channels]; channels];
    let norm = 1.0 / spatial as f64;
    for i in 0..channels {
        for j in i..channels {
            let mut dot = 0.0;
            for s in 0..spatial {
                dot += features[i * spatial + s] * features[j * spatial + s];
            }
            let v = dot * norm;
            gram[i][j] = v;
            gram[j][i] = v;
        }
    }
    gram
}

fn style_gram_gradient(
    features: &[f64], out_gram: &[Vec<f64>], style_gram: &[Vec<f64>],
    channels: usize, spatial: usize,
) -> Vec<f64> {
    let mut grad = vec![0.0; features.len()];
    let scale = 2.0 / (channels as f64 * channels as f64 * spatial as f64 * spatial as f64);
    for c in 0..channels {
        for s in 0..spatial {
            let mut g = 0.0;
            for j in 0..channels {
                g += (out_gram[c][j] - style_gram[c][j]) * features[j * spatial + s];
            }
            grad[c * spatial + s] = scale * g;
        }
    }
    grad
}

// ─── Backward pass: backprop gradient through conv layers to RGB pixels ─────

fn backprop_to_rgb(
    feat_grad: &[f64], lf: &LayerFeatures, layer_idx: usize,
    orig_h: usize, orig_w: usize, filters: &FilterBank,
) -> Vec<f64> {
    // Backprop through ReLU: zero grad where feature was <= 0
    let mut grad = feat_grad.to_vec();
    for (i, &f) in lf.data.iter().enumerate() {
        if f <= 0.0 { grad[i] = 0.0; }
    }

    // Backprop through conv: transposed convolution
    let layer_filter = &filters.layers[layer_idx];
    let in_ch = layer_filter.in_ch;
    let out_ch = layer_filter.out_ch;
    let h = lf.h;
    let w = lf.w;

    let mut input_grad = vec![0.0; in_ch * h * w];
    for oc in 0..out_ch {
        for y in 0..h {
            for x in 0..w {
                let g = grad[oc * h * w + y * w + x];
                if g == 0.0 { continue; }
                for ic in 0..in_ch {
                    let base = (oc * in_ch + ic) * 9;
                    for ky in 0..3 {
                        for kx in 0..3 {
                            let sy = (y as isize + ky as isize - 1).clamp(0, h as isize - 1) as usize;
                            let sx = (x as isize + kx as isize - 1).clamp(0, w as isize - 1) as usize;
                            input_grad[ic * h * w + sy * w + sx] += g * layer_filter.weights[base + ky * 3 + kx];
                        }
                    }
                }
            }
        }
    }

    // If layer > 0, we need to backprop through pooling and previous layers
    // For efficiency, we approximate: just upsample the gradient back to original size
    if layer_idx == 0 {
        // Layer 0 input is RGB at full resolution — convert planar grad to HWC
        planar_to_hwc(&input_grad, 3, orig_h, orig_w)
    } else {
        // Approximate: upsample gradient to original resolution and project to RGB
        let upsampled = upsample_grad(&input_grad, in_ch, h, w, orig_h, orig_w);
        // Project multi-channel gradient to 3-channel RGB via averaging channel groups
        project_to_rgb(&upsampled, in_ch, orig_h, orig_w)
    }
}

fn upsample_grad(grad: &[f64], ch: usize, h: usize, w: usize, target_h: usize, target_w: usize) -> Vec<f64> {
    let mut out = vec![0.0; ch * target_h * target_w];
    for c in 0..ch {
        for ty in 0..target_h {
            for tx in 0..target_w {
                let sy = (ty * h / target_h).min(h - 1);
                let sx = (tx * w / target_w).min(w - 1);
                out[c * target_h * target_w + ty * target_w + tx] = grad[c * h * w + sy * w + sx];
            }
        }
    }
    out
}

fn project_to_rgb(grad: &[f64], ch: usize, h: usize, w: usize) -> Vec<f64> {
    let pixels = h * w;
    let mut rgb = vec![0.0; pixels * 3];
    let ch_per_color = (ch / 3).max(1);
    for p in 0..pixels {
        for c in 0..ch {
            let color_idx = (c * 3 / ch).min(2);
            rgb[p * 3 + color_idx] += grad[c * pixels + p] / ch_per_color as f64;
        }
    }
    rgb
}

fn planar_to_hwc(planar: &[f64], ch: usize, h: usize, w: usize) -> Vec<f64> {
    let pixels = h * w;
    let mut hwc = vec![0.0; pixels * ch];
    for c in 0..ch.min(3) {
        for p in 0..pixels {
            hwc[p * 3 + c] = planar[c * pixels + p];
        }
    }
    hwc
}

// ─── Utility: convert HWC interleaved to planar RGB ─────────────────────────

/// Resize any HWC image to target dimensions and return as planar RGB.
fn resize_to_planar(image: &[f64], channels: usize, target_h: usize, target_w: usize) -> Vec<f64> {
    let src_pixels = image.len() / channels;
    // Guess source dimensions (assume square-ish if we can't determine)
    let src_w = (src_pixels as f64).sqrt() as usize;
    let src_h = if src_w > 0 { src_pixels / src_w } else { 0 };
    let mut planar = vec![0.0; 3 * target_h * target_w];
    for ty in 0..target_h {
        for tx in 0..target_w {
            let sy = if target_h > 1 && src_h > 1 { ty * (src_h - 1) / (target_h - 1) } else { 0 };
            let sx = if target_w > 1 && src_w > 1 { tx * (src_w - 1) / (target_w - 1) } else { 0 };
            let src_idx = (sy * src_w + sx) * channels;
            for c in 0..3 {
                let val = if src_idx + c < image.len() { image[src_idx + c] } else { 0.0 };
                planar[c * target_h * target_w + ty * target_w + tx] = val;
            }
        }
    }
    planar
}

fn to_rgb_planar(image: &[f64], channels: usize) -> Vec<f64> {
    let pixels = image.len() / channels;
    let mut planar = vec![0.0; 3 * pixels];
    for p in 0..pixels {
        for c in 0..3 {
            planar[c * pixels + p] = image[p * channels + c];
        }
    }
    planar
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_values() {
        let config = StyleTransferConfig::default();
        assert!((config.style_weight - 1e6).abs() < 1e-10);
        assert!((config.content_weight - 1.0).abs() < 1e-10);
        assert_eq!(config.iterations, 300);
        assert!((config.learning_rate - 0.01).abs() < 1e-10);
    }

    #[test]
    fn transfer_output_matches_content_dimensions() {
        let config = StyleTransferConfig { iterations: 5, ..Default::default() };
        let model = MLStyleTransfer::new(config);
        let style = vec![0.5; 4 * 4 * 3];
        let content = vec![0.3; 8 * 8 * 3];
        let result = model.transfer(&style, &content, (8, 8, 3)).unwrap();
        assert_eq!(result.len(), 8 * 8 * 3);
    }

    #[test]
    fn error_fewer_than_3_channels() {
        let model = MLStyleTransfer::new(StyleTransferConfig::default());
        let result = model.transfer(&vec![0.5; 16], &vec![0.3; 128], (8, 8, 2));
        assert!(result.is_err());
    }

    #[test]
    fn error_content_image_size_mismatch() {
        let model = MLStyleTransfer::new(StyleTransferConfig::default());
        let result = model.transfer(&vec![0.5; 48], &vec![0.3; 10], (8, 8, 3));
        assert!(result.is_err());
    }

    #[test]
    fn error_style_image_too_small() {
        let model = MLStyleTransfer::new(StyleTransferConfig::default());
        let result = model.transfer(&vec![0.5; 2], &vec![0.3; 48], (4, 4, 3));
        assert!(result.is_err());
    }

    #[test]
    fn output_values_in_valid_range() {
        let config = StyleTransferConfig { iterations: 20, ..Default::default() };
        let model = MLStyleTransfer::new(config);
        let result = model.transfer(&vec![0.8; 48], &vec![0.2; 8*8*3], (8, 8, 3)).unwrap();
        for &v in &result { assert!((0.0..=1.0).contains(&v)); }
    }

    #[test]
    fn zero_iterations_returns_content_copy() {
        let config = StyleTransferConfig { iterations: 0, ..Default::default() };
        let model = MLStyleTransfer::new(config);
        let content: Vec<f64> = (0..48).map(|i| i as f64 / 48.0).collect();
        let result = model.transfer(&vec![0.9; 48], &content, (4, 4, 3)).unwrap();
        for (o, c) in result.iter().zip(content.iter()) {
            assert!((o - c).abs() < 1e-10);
        }
    }

    #[test]
    fn style_produces_visible_change() {
        let config = StyleTransferConfig { style_weight: 1e8, iterations: 50, ..Default::default() };
        let model = MLStyleTransfer::new(config);
        let content = vec![0.3; 16 * 16 * 3];
        let style = vec![0.9; 16 * 16 * 3];
        let result = model.transfer(&style, &content, (16, 16, 3)).unwrap();
        let diff: f64 = result.iter().zip(content.iter()).map(|(o, c)| (o - c).abs()).sum();
        assert!(diff > 1.0, "Style transfer should produce visible change, diff={}", diff);
    }
}
