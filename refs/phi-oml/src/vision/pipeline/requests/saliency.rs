//! Saliency detection requests for visual attention analysis.
//!
//! Provides Vision requests for generating attention-based saliency heat maps,
//! matching Apple's VNGenerateAttentionBasedSaliencyImageRequest pattern.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, ImageTensor, ObservationPayload, VNObservation, VNRequest,
    VNRequestHandler,
};

// ─── VNGenerateAttentionBasedSaliencyImageRequest ───────────────────────────

/// Generates an attention-based saliency heat map indicating regions of
/// visual interest in the input image.
///
/// Produces a single `VNObservation` with a `SaliencyMap` payload containing
/// an `ImageTensor` of the same spatial dimensions as the input image, with
/// values in [0.0, 1.0] indicating visual attention likelihood.
///
/// Higher values indicate regions more likely to attract human visual attention.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNGenerateAttentionBasedSaliencyImageRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
///
/// let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
/// request.execute(&handler).unwrap();
/// let results = request.results();
/// ```
#[derive(Debug, Clone)]
pub struct VNGenerateAttentionBasedSaliencyImageRequest {
    observations: Vec<VNObservation>,
}

impl VNGenerateAttentionBasedSaliencyImageRequest {
    /// Creates a new attention-based saliency image request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNGenerateAttentionBasedSaliencyImageRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNGenerateAttentionBasedSaliencyImageRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let (height, width) = spatial_dimensions(shape);
        let data = handler.image().data();

        // Generate a saliency heat map with the same spatial dimensions as input
        let heat_map_data = generate_saliency_map(data, height, width);
        let heat_map = ImageTensor::new(heat_map_data, vec![height, width])?;

        self.observations.push(VNObservation {
            confidence: 0.9,
            uuid: next_observation_id(),
            payload: ObservationPayload::SaliencyMap { heat_map },
        });

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Extract spatial dimensions (height, width) from a shape.
/// Handles [C, H, W], [H, W], and [B, C, H, W] layouts.
fn spatial_dimensions(shape: &[usize]) -> (usize, usize) {
    match shape.len() {
        2 => (shape[0], shape[1]),
        3 => (shape[1], shape[2]),
        4 => (shape[2], shape[3]),
        _ => {
            let h = shape.get(shape.len().saturating_sub(2)).copied().unwrap_or(1);
            let w = shape.last().copied().unwrap_or(1);
            (h, w)
        }
    }
}

/// Generate a simulated attention-based saliency heat map.
///
/// Uses a combination of center bias and local contrast to simulate
/// visual attention. The center of the image receives higher saliency
/// (center bias), and regions with higher local variance in pixel values
/// also receive elevated saliency scores.
///
/// All output values are clamped to [0.0, 1.0].
fn generate_saliency_map(image_data: &[f32], height: usize, width: usize) -> Vec<f32> {
    let total = height * width;
    let mut heat_map = vec![0.0f32; total];

    // Compute center bias: pixels closer to center get higher base saliency
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    let max_dist = ((cx * cx) + (cy * cy)).sqrt();

    // Compute a global mean for contrast detection
    let global_mean = if !image_data.is_empty() {
        image_data.iter().sum::<f32>() / image_data.len() as f32
    } else {
        0.5
    };

    for row in 0..height {
        for col in 0..width {
            let idx = row * width + col;

            // Center bias component (Gaussian-like falloff from center)
            let dx = col as f32 - cx;
            let dy = row as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let center_bias = 1.0 - (dist / max_dist).min(1.0);
            let center_bias = center_bias * center_bias; // Sharper falloff

            // Local contrast component based on deviation from mean
            let pixel_val = sample_pixel(image_data, idx, height, width);
            let contrast = (pixel_val - global_mean).abs().min(1.0);

            // Combine center bias and contrast
            let saliency = center_bias * 0.6 + contrast * 0.4;

            heat_map[idx] = saliency.clamp(0.0, 1.0);
        }
    }

    heat_map
}

/// Sample a pixel value from image data at the given spatial index.
///
/// For multi-channel images, averages across channels at the spatial position.
fn sample_pixel(image_data: &[f32], spatial_idx: usize, height: usize, width: usize) -> f32 {
    let spatial_size = height * width;
    if image_data.is_empty() || spatial_size == 0 {
        return 0.5;
    }

    let num_channels = image_data.len() / spatial_size;
    if num_channels == 0 {
        return image_data.get(spatial_idx).copied().unwrap_or(0.5);
    }

    // Average across channels at this spatial position
    let mut sum = 0.0f32;
    let mut count = 0;
    for c in 0..num_channels {
        let data_idx = c * spatial_size + spatial_idx;
        if let Some(&val) = image_data.get(data_idx) {
            sum += val;
            count += 1;
        }
    }

    if count > 0 {
        sum / count as f32
    } else {
        0.5
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_saliency_basic() {
        let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];
        assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);

        match &obs.payload {
            ObservationPayload::SaliencyMap { heat_map } => {
                // Output should have same spatial dimensions as input
                assert_eq!(heat_map.shape(), &[64, 64]);
                // All values should be in [0, 1]
                for &v in heat_map.data() {
                    assert!(v >= 0.0 && v <= 1.0);
                }
            }
            _ => panic!("Expected SaliencyMap payload"),
        }
    }

    #[test]
    fn test_saliency_matches_input_dimensions() {
        let image = ImageTensor::new(vec![0.3; 3 * 100 * 200], vec![3, 100, 200]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
        request.execute(&handler).unwrap();

        match &request.results()[0].payload {
            ObservationPayload::SaliencyMap { heat_map } => {
                assert_eq!(heat_map.shape(), &[100, 200]);
            }
            _ => panic!("Expected SaliencyMap payload"),
        }
    }

    #[test]
    fn test_saliency_2d_image() {
        // Test with a 2D image (H, W) — no channel dimension
        let image = ImageTensor::new(vec![0.7; 32 * 32], vec![32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
        request.execute(&handler).unwrap();

        match &request.results()[0].payload {
            ObservationPayload::SaliencyMap { heat_map } => {
                assert_eq!(heat_map.shape(), &[32, 32]);
                for &v in heat_map.data() {
                    assert!(v >= 0.0 && v <= 1.0);
                }
            }
            _ => panic!("Expected SaliencyMap payload"),
        }
    }

    #[test]
    fn test_saliency_center_bias() {
        // With uniform pixel values, center should have higher saliency than corners
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
        request.execute(&handler).unwrap();

        match &request.results()[0].payload {
            ObservationPayload::SaliencyMap { heat_map } => {
                let data = heat_map.data();
                let center_idx = 16 * 32 + 16; // center pixel
                let corner_idx = 0; // top-left corner

                // Center should have higher saliency than corner
                assert!(data[center_idx] > data[corner_idx]);
            }
            _ => panic!("Expected SaliencyMap payload"),
        }
    }

    #[test]
    fn test_saliency_default() {
        let request = VNGenerateAttentionBasedSaliencyImageRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_saliency_clears_previous_results() {
        let image = ImageTensor::new(vec![0.5; 3 * 16 * 16], vec![3, 16, 16]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_saliency_small_image() {
        let image = ImageTensor::new(vec![0.5; 3 * 2 * 2], vec![3, 2, 2]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateAttentionBasedSaliencyImageRequest::new();
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        match &request.results()[0].payload {
            ObservationPayload::SaliencyMap { heat_map } => {
                assert_eq!(heat_map.shape(), &[2, 2]);
                for &v in heat_map.data() {
                    assert!(v >= 0.0 && v <= 1.0);
                }
            }
            _ => panic!("Expected SaliencyMap payload"),
        }
    }

    #[test]
    fn test_saliency_deterministic() {
        let data = vec![0.42; 3 * 32 * 32];
        let image1 = ImageTensor::new(data.clone(), vec![3, 32, 32]).unwrap();
        let image2 = ImageTensor::new(data, vec![3, 32, 32]).unwrap();

        let handler1 = VNRequestHandler::new(image1).unwrap();
        let handler2 = VNRequestHandler::new(image2).unwrap();

        let mut req1 = VNGenerateAttentionBasedSaliencyImageRequest::new();
        let mut req2 = VNGenerateAttentionBasedSaliencyImageRequest::new();

        req1.execute(&handler1).unwrap();
        req2.execute(&handler2).unwrap();

        match (&req1.results()[0].payload, &req2.results()[0].payload) {
            (
                ObservationPayload::SaliencyMap { heat_map: hm1 },
                ObservationPayload::SaliencyMap { heat_map: hm2 },
            ) => {
                assert_eq!(hm1.data(), hm2.data());
            }
            _ => panic!("Expected SaliencyMap payloads"),
        }
    }
}
