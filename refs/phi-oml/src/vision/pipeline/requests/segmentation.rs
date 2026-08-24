//! Segmentation requests for person and foreground instance mask generation.
//!
//! Provides Vision requests for generating person segmentation masks and
//! foreground instance masks, matching Apple's VNGeneratePersonSegmentationRequest
//! and VNGenerateForegroundInstanceMaskRequest patterns.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, ImageTensor, ObservationPayload, QualityLevel, VNObservation, VNRequest,
    VNRequestHandler,
};

// ─── VNGeneratePersonSegmentationRequest ────────────────────────────────────

/// Generates a person segmentation mask where each pixel indicates person (1.0)
/// or background (0.0).
///
/// The quality level controls the speed/quality tradeoff for mask generation:
/// - `Fast`: Lower resolution mask, fastest processing
/// - `Balanced`: Medium resolution mask
/// - `Accurate`: Full resolution mask, slowest processing
///
/// Produces a single `VNObservation` with a `PersonSegmentation` payload
/// containing an `ImageTensor` of shape [H, W] with values in [0.0, 1.0].
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNGeneratePersonSegmentationRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor, QualityLevel};
///
/// let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNGeneratePersonSegmentationRequest::new(QualityLevel::Balanced);
/// request.execute(&handler).unwrap();
/// let results = request.results();
/// ```
#[derive(Debug, Clone)]
pub struct VNGeneratePersonSegmentationRequest {
    /// Quality level controlling speed/quality tradeoff.
    pub quality_level: QualityLevel,
    observations: Vec<VNObservation>,
}

impl VNGeneratePersonSegmentationRequest {
    /// Creates a new person segmentation request with the specified quality level.
    pub fn new(quality_level: QualityLevel) -> Self {
        Self {
            quality_level,
            observations: Vec::new(),
        }
    }
}

impl Default for VNGeneratePersonSegmentationRequest {
    fn default() -> Self {
        Self::new(QualityLevel::Balanced)
    }
}

impl VNRequest for VNGeneratePersonSegmentationRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let (height, width) = spatial_dimensions(shape);

        // Determine output resolution based on quality level
        let (out_h, out_w) = match self.quality_level {
            QualityLevel::Fast => (height / 4.max(1), width / 4.max(1)),
            QualityLevel::Balanced => (height / 2.max(1), width / 2.max(1)),
            QualityLevel::Accurate => (height, width),
        };

        // Ensure minimum dimensions of 1x1
        let out_h = out_h.max(1);
        let out_w = out_w.max(1);

        // Generate a simulated person segmentation mask based on image data.
        // Uses a simple center-biased elliptical mask to simulate person detection.
        let mask_data = generate_person_mask(handler.image().data(), out_h, out_w);
        let mask = ImageTensor::new(mask_data, vec![out_h, out_w])?;

        self.observations.push(VNObservation {
            confidence: quality_confidence(self.quality_level),
            uuid: next_observation_id(),
            payload: ObservationPayload::PersonSegmentation { mask },
        });

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNGenerateForegroundInstanceMaskRequest ────────────────────────────────

/// Generates per-instance segmentation masks separating individual foreground
/// objects from the background.
///
/// Produces a single `VNObservation` with a `ForegroundInstanceMask` payload
/// containing a `Vec<ImageTensor>` where each tensor is a binary mask of
/// shape [H, W] for one foreground instance.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNGenerateForegroundInstanceMaskRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
///
/// let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNGenerateForegroundInstanceMaskRequest::new();
/// request.execute(&handler).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct VNGenerateForegroundInstanceMaskRequest {
    observations: Vec<VNObservation>,
}

impl VNGenerateForegroundInstanceMaskRequest {
    /// Creates a new foreground instance mask request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNGenerateForegroundInstanceMaskRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNGenerateForegroundInstanceMaskRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let (height, width) = spatial_dimensions(shape);
        let data = handler.image().data();

        // Determine number of foreground instances based on image data
        let instance_count = simulated_instance_count(data);

        // Generate per-instance masks
        let mut masks = Vec::with_capacity(instance_count);
        for i in 0..instance_count {
            let mask_data = generate_instance_mask(data, height, width, i, instance_count);
            let mask = ImageTensor::new(mask_data, vec![height, width])?;
            masks.push(mask);
        }

        self.observations.push(VNObservation {
            confidence: 0.9,
            uuid: next_observation_id(),
            payload: ObservationPayload::ForegroundInstanceMask { masks },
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

/// Generate a simulated person segmentation mask.
///
/// Creates a center-biased elliptical mask to simulate a person standing
/// in the center of the frame. Values are in [0.0, 1.0].
fn generate_person_mask(image_data: &[f32], height: usize, width: usize) -> Vec<f32> {
    let total = height * width;
    let mut mask = vec![0.0f32; total];

    // Use image data to determine mask characteristics
    let sample_val = if !image_data.is_empty() {
        image_data[0].abs().min(1.0)
    } else {
        0.5
    };

    // Generate an elliptical mask centered in the image
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    let rx = width as f32 * (0.2 + sample_val * 0.15); // horizontal radius
    let ry = height as f32 * (0.35 + sample_val * 0.1); // vertical radius

    for row in 0..height {
        for col in 0..width {
            let dx = (col as f32 - cx) / rx;
            let dy = (row as f32 - cy) / ry;
            let dist_sq = dx * dx + dy * dy;

            // Smooth falloff at the boundary
            let value = if dist_sq <= 0.8 {
                1.0
            } else if dist_sq <= 1.0 {
                // Smooth transition from 1.0 to 0.0
                let t = (dist_sq - 0.8) / 0.2;
                1.0 - t
            } else {
                0.0
            };

            mask[row * width + col] = value.clamp(0.0, 1.0);
        }
    }

    mask
}

/// Determine the number of foreground instances based on image data.
fn simulated_instance_count(data: &[f32]) -> usize {
    if data.is_empty() {
        return 1;
    }

    // Use a deterministic hash of pixel data to determine instance count (1-3)
    let sample_sum: f32 = data
        .iter()
        .step_by((data.len() / 32).max(1))
        .sum();
    let hash_val = (sample_sum.abs() * 100.0) as usize;

    (hash_val % 3) + 1 // 1 to 3 instances
}

/// Generate a mask for a specific foreground instance.
///
/// Each instance gets a different spatial region of the image.
fn generate_instance_mask(
    _data: &[f32],
    height: usize,
    width: usize,
    instance_index: usize,
    total_instances: usize,
) -> Vec<f32> {
    let total = height * width;
    let mut mask = vec![0.0f32; total];

    // Divide the image horizontally among instances
    let region_width = width as f32 / total_instances as f32;
    let region_start = (instance_index as f32 * region_width) as usize;
    let region_end = ((instance_index + 1) as f32 * region_width) as usize;

    // Create an elliptical mask within this instance's region
    let cx = (region_start + region_end) as f32 / 2.0;
    let cy = height as f32 / 2.0;
    let rx = region_width * 0.35;
    let ry = height as f32 * 0.35;

    for row in 0..height {
        for col in 0..width {
            let dx = (col as f32 - cx) / rx.max(1.0);
            let dy = (row as f32 - cy) / ry.max(1.0);
            let dist_sq = dx * dx + dy * dy;

            if dist_sq <= 1.0 {
                mask[row * width + col] = 1.0;
            }
        }
    }

    mask
}

/// Return a confidence score based on quality level.
fn quality_confidence(quality: QualityLevel) -> f32 {
    match quality {
        QualityLevel::Fast => 0.75,
        QualityLevel::Balanced => 0.85,
        QualityLevel::Accurate => 0.95,
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_person_segmentation_basic() {
        let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGeneratePersonSegmentationRequest::new(QualityLevel::Accurate);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];
        assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);

        match &obs.payload {
            ObservationPayload::PersonSegmentation { mask } => {
                // Accurate quality should produce full-resolution mask
                assert_eq!(mask.shape(), &[64, 64]);
                // All values should be in [0, 1]
                for &v in mask.data() {
                    assert!(v >= 0.0 && v <= 1.0);
                }
            }
            _ => panic!("Expected PersonSegmentation payload"),
        }
    }

    #[test]
    fn test_person_segmentation_fast_quality() {
        let image = ImageTensor::new(vec![0.3; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGeneratePersonSegmentationRequest::new(QualityLevel::Fast);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];

        match &obs.payload {
            ObservationPayload::PersonSegmentation { mask } => {
                // Fast quality produces lower resolution
                assert_eq!(mask.shape(), &[16, 16]);
                for &v in mask.data() {
                    assert!(v >= 0.0 && v <= 1.0);
                }
            }
            _ => panic!("Expected PersonSegmentation payload"),
        }
    }

    #[test]
    fn test_person_segmentation_balanced_quality() {
        let image = ImageTensor::new(vec![0.6; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGeneratePersonSegmentationRequest::new(QualityLevel::Balanced);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];

        match &obs.payload {
            ObservationPayload::PersonSegmentation { mask } => {
                // Balanced quality produces medium resolution
                assert_eq!(mask.shape(), &[32, 32]);
                for &v in mask.data() {
                    assert!(v >= 0.0 && v <= 1.0);
                }
            }
            _ => panic!("Expected PersonSegmentation payload"),
        }
    }

    #[test]
    fn test_person_segmentation_confidence_by_quality() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut fast = VNGeneratePersonSegmentationRequest::new(QualityLevel::Fast);
        let mut balanced = VNGeneratePersonSegmentationRequest::new(QualityLevel::Balanced);
        let mut accurate = VNGeneratePersonSegmentationRequest::new(QualityLevel::Accurate);

        fast.execute(&handler).unwrap();
        balanced.execute(&handler).unwrap();
        accurate.execute(&handler).unwrap();

        assert!(fast.results()[0].confidence < balanced.results()[0].confidence);
        assert!(balanced.results()[0].confidence < accurate.results()[0].confidence);
    }

    #[test]
    fn test_person_segmentation_default() {
        let request = VNGeneratePersonSegmentationRequest::default();
        assert!(request.results().is_empty());
        assert_eq!(request.quality_level, QualityLevel::Balanced);
    }

    #[test]
    fn test_person_segmentation_clears_previous_results() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGeneratePersonSegmentationRequest::new(QualityLevel::Accurate);
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_person_segmentation_small_image() {
        // Even very small images should produce a valid mask
        let image = ImageTensor::new(vec![0.5; 3 * 2 * 2], vec![3, 2, 2]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGeneratePersonSegmentationRequest::new(QualityLevel::Accurate);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        match &request.results()[0].payload {
            ObservationPayload::PersonSegmentation { mask } => {
                assert_eq!(mask.shape(), &[2, 2]);
            }
            _ => panic!("Expected PersonSegmentation payload"),
        }
    }

    #[test]
    fn test_foreground_instance_mask_basic() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateForegroundInstanceMaskRequest::new();
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];
        assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);

        match &obs.payload {
            ObservationPayload::ForegroundInstanceMask { masks } => {
                assert!(!masks.is_empty());
                assert!(masks.len() <= 3);

                for mask in masks {
                    assert_eq!(mask.shape(), &[32, 32]);
                    for &v in mask.data() {
                        assert!(v == 0.0 || v == 1.0);
                    }
                }
            }
            _ => panic!("Expected ForegroundInstanceMask payload"),
        }
    }

    #[test]
    fn test_foreground_instance_mask_default() {
        let request = VNGenerateForegroundInstanceMaskRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_foreground_instance_mask_clears_previous() {
        let image = ImageTensor::new(vec![0.5; 3 * 16 * 16], vec![3, 16, 16]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateForegroundInstanceMaskRequest::new();
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_foreground_instance_mask_2d_image() {
        // Test with a 2D image (H, W) — no channel dimension
        let image = ImageTensor::new(vec![0.7; 16 * 16], vec![16, 16]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateForegroundInstanceMaskRequest::new();
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        match &request.results()[0].payload {
            ObservationPayload::ForegroundInstanceMask { masks } => {
                for mask in masks {
                    assert_eq!(mask.shape(), &[16, 16]);
                }
            }
            _ => panic!("Expected ForegroundInstanceMask payload"),
        }
    }

    #[test]
    fn test_spatial_dimensions_various_shapes() {
        assert_eq!(spatial_dimensions(&[64, 64]), (64, 64));
        assert_eq!(spatial_dimensions(&[3, 128, 256]), (128, 256));
        assert_eq!(spatial_dimensions(&[1, 3, 64, 64]), (64, 64));
    }
}
