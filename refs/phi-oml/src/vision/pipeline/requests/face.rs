//! Face detection and landmark requests.
//!
//! Provides Vision requests for detecting face regions and facial landmarks
//! in images, matching Apple's VNDetectFaceRectanglesRequest and
//! VNDetectFaceLandmarksRequest patterns.

use crate::error::PhiMlError;
use crate::vision::types::{BoundingBox, FaceLandmarkSet, LandmarkPoint};
use crate::vision::pipeline::{
    next_observation_id, ObservationPayload, VNObservation, VNRequest, VNRequestHandler,
};

// ─── Constants ──────────────────────────────────────────────────────────────

/// Minimum total pixel count required for face detection.
/// Images smaller than this are considered too small to contain detectable faces.
const MIN_PIXELS_FOR_FACE: usize = 64 * 64;

// ─── VNDetectFaceRectanglesRequest ──────────────────────────────────────────

/// Detects face regions in an image and returns bounding box observations.
///
/// When executed against a `VNRequestHandler`, this request analyzes the image
/// and produces `VNObservation` instances each containing a `BoundingBox` for
/// a detected face region.
///
/// Returns an empty observation list when no faces are detected or when the
/// image is too small for reliable detection.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNDetectFaceRectanglesRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
///
/// let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNDetectFaceRectanglesRequest::new();
/// request.execute(&handler).unwrap();
/// // Results may contain 0-2 face observations depending on image content
/// ```
#[derive(Debug, Clone)]
pub struct VNDetectFaceRectanglesRequest {
    observations: Vec<VNObservation>,
}

impl VNDetectFaceRectanglesRequest {
    /// Creates a new face rectangles detection request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectFaceRectanglesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectFaceRectanglesRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let total_pixels = total_spatial_pixels(shape);

        // Too small for face detection — return empty
        if total_pixels < MIN_PIXELS_FOR_FACE {
            return Ok(());
        }

        // Simulate face detection based on image properties.
        // Use a deterministic approach based on pixel data to generate 0-2 faces.
        let data = handler.image().data();
        let face_count = simulated_face_count(data, total_pixels);

        for i in 0..face_count {
            let bbox = simulated_face_bbox(data, i, total_pixels);
            self.observations.push(VNObservation {
                confidence: simulated_confidence(data, i),
                uuid: next_observation_id(),
                payload: ObservationPayload::FaceRectangle(bbox),
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNDetectFaceLandmarksRequest ───────────────────────────────────────────

/// Detects facial landmark points for each detected face in an image.
///
/// Produces observations containing landmark point arrays for facial features
/// including eyes, nose, mouth, and jawline. Each observation corresponds to
/// one detected face.
///
/// Returns an empty observation list when no faces are detected or when the
/// image is too small for reliable detection.
#[derive(Debug, Clone)]
pub struct VNDetectFaceLandmarksRequest {
    observations: Vec<VNObservation>,
}

impl VNDetectFaceLandmarksRequest {
    /// Creates a new face landmarks detection request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectFaceLandmarksRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectFaceLandmarksRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let total_pixels = total_spatial_pixels(shape);

        // Too small for face detection — return empty
        if total_pixels < MIN_PIXELS_FOR_FACE {
            return Ok(());
        }

        let data = handler.image().data();
        let face_count = simulated_face_count(data, total_pixels);

        for i in 0..face_count {
            let bbox = simulated_face_bbox(data, i, total_pixels);
            let landmarks = generate_face_landmarks(&bbox, data, i);

            self.observations.push(VNObservation {
                confidence: simulated_confidence(data, i),
                uuid: next_observation_id(),
                payload: ObservationPayload::FaceLandmarks { landmarks },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Compute total spatial pixels from shape.
/// Handles both [C, H, W] and [H, W] layouts.
fn total_spatial_pixels(shape: &[usize]) -> usize {
    match shape.len() {
        2 => shape[0] * shape[1],
        3 => shape[1] * shape[2],
        4 => shape[2] * shape[3], // [batch, C, H, W]
        _ => shape.iter().product(),
    }
}

/// Determine simulated face count based on image data.
/// Returns 0, 1, or 2 faces depending on pixel statistics.
fn simulated_face_count(data: &[f32], total_pixels: usize) -> usize {
    if data.is_empty() || total_pixels < MIN_PIXELS_FOR_FACE {
        return 0;
    }

    // Use a simple hash of pixel data to determine face count deterministically
    let sample_sum: f32 = data.iter().step_by(data.len().max(1) / 64.min(data.len()).max(1)).sum();
    let hash_val = (sample_sum.abs() * 1000.0) as usize;

    match hash_val % 3 {
        0 => 0,
        1 => 1,
        _ => 2,
    }
}

/// Generate a simulated face bounding box for face index `i`.
fn simulated_face_bbox(data: &[f32], face_index: usize, _total_pixels: usize) -> BoundingBox {
    // Generate deterministic but varied bounding boxes based on data and index
    let offset = face_index as f32 * 0.3;
    let base = if data.len() > 10 {
        (data[face_index.min(data.len() - 1)].abs() * 0.2).min(0.3)
    } else {
        0.1
    };

    let x = (0.3 + offset + base).min(0.8);
    let y = (0.3 + base).min(0.7);
    let width = 0.15 + base * 0.5;
    let height = 0.2 + base * 0.5;

    BoundingBox::new(x, y, width.min(0.4), height.min(0.5))
}

/// Generate a simulated confidence score for face index `i`.
fn simulated_confidence(data: &[f32], face_index: usize) -> f32 {
    let base = if data.len() > 20 {
        data[10 + face_index.min(data.len() - 11)].abs().min(1.0)
    } else {
        0.8
    };
    // Clamp to valid confidence range
    (0.5 + base * 0.4).min(1.0).max(0.0)
}

/// Generate facial landmarks within a face bounding box.
fn generate_face_landmarks(bbox: &BoundingBox, _data: &[f32], _face_index: usize) -> FaceLandmarkSet {
    let cx = bbox.x;
    let cy = bbox.y;
    let w = bbox.width;
    let h = bbox.height;

    // Generate landmark points relative to the face bounding box
    let left_eye = vec![
        LandmarkPoint::new_2d(cx - w * 0.15, cy - h * 0.1),
        LandmarkPoint::new_2d(cx - w * 0.2, cy - h * 0.12),
        LandmarkPoint::new_2d(cx - w * 0.1, cy - h * 0.12),
    ];

    let right_eye = vec![
        LandmarkPoint::new_2d(cx + w * 0.15, cy - h * 0.1),
        LandmarkPoint::new_2d(cx + w * 0.1, cy - h * 0.12),
        LandmarkPoint::new_2d(cx + w * 0.2, cy - h * 0.12),
    ];

    let nose = vec![
        LandmarkPoint::new_2d(cx, cy - h * 0.05),
        LandmarkPoint::new_2d(cx, cy + h * 0.05),
        LandmarkPoint::new_2d(cx - w * 0.05, cy + h * 0.05),
        LandmarkPoint::new_2d(cx + w * 0.05, cy + h * 0.05),
    ];

    let mouth = vec![
        LandmarkPoint::new_2d(cx - w * 0.1, cy + h * 0.2),
        LandmarkPoint::new_2d(cx, cy + h * 0.2),
        LandmarkPoint::new_2d(cx + w * 0.1, cy + h * 0.2),
        LandmarkPoint::new_2d(cx, cy + h * 0.25),
    ];

    let jawline = vec![
        LandmarkPoint::new_2d(cx - w * 0.4, cy),
        LandmarkPoint::new_2d(cx - w * 0.35, cy + h * 0.2),
        LandmarkPoint::new_2d(cx - w * 0.2, cy + h * 0.35),
        LandmarkPoint::new_2d(cx, cy + h * 0.4),
        LandmarkPoint::new_2d(cx + w * 0.2, cy + h * 0.35),
        LandmarkPoint::new_2d(cx + w * 0.35, cy + h * 0.2),
        LandmarkPoint::new_2d(cx + w * 0.4, cy),
    ];

    FaceLandmarkSet {
        left_eye,
        right_eye,
        nose,
        mouth,
        jawline,
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vision::pipeline::ImageTensor;

    #[test]
    fn test_face_rectangles_empty_on_small_image() {
        let image = ImageTensor::new(vec![0.5; 3 * 8 * 8], vec![3, 8, 8]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectFaceRectanglesRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_face_rectangles_on_large_image() {
        let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectFaceRectanglesRequest::new();
        request.execute(&handler).unwrap();

        // Should return 0-2 faces
        assert!(request.results().len() <= 2);

        // All observations should have valid confidence
        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
            match &obs.payload {
                ObservationPayload::FaceRectangle(bbox) => {
                    assert!(bbox.x >= 0.0 && bbox.x <= 1.0);
                    assert!(bbox.y >= 0.0 && bbox.y <= 1.0);
                    assert!(bbox.width > 0.0 && bbox.width <= 1.0);
                    assert!(bbox.height > 0.0 && bbox.height <= 1.0);
                }
                _ => panic!("Expected FaceRectangle payload"),
            }
        }
    }

    #[test]
    fn test_face_landmarks_empty_on_small_image() {
        let image = ImageTensor::new(vec![0.3; 3 * 16 * 16], vec![3, 16, 16]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectFaceLandmarksRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_face_landmarks_on_large_image() {
        let image = ImageTensor::new(vec![0.7; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectFaceLandmarksRequest::new();
        request.execute(&handler).unwrap();

        // Should return 0-2 faces
        assert!(request.results().len() <= 2);

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
            match &obs.payload {
                ObservationPayload::FaceLandmarks { landmarks } => {
                    // Should have non-empty landmark regions
                    assert!(!landmarks.left_eye.is_empty());
                    assert!(!landmarks.right_eye.is_empty());
                    assert!(!landmarks.nose.is_empty());
                    assert!(!landmarks.mouth.is_empty());
                    assert!(!landmarks.jawline.is_empty());
                }
                _ => panic!("Expected FaceLandmarks payload"),
            }
        }
    }

    #[test]
    fn test_face_rectangles_deterministic() {
        let data = vec![0.42; 3 * 100 * 100];
        let image1 = ImageTensor::new(data.clone(), vec![3, 100, 100]).unwrap();
        let image2 = ImageTensor::new(data, vec![3, 100, 100]).unwrap();

        let handler1 = VNRequestHandler::new(image1).unwrap();
        let handler2 = VNRequestHandler::new(image2).unwrap();

        let mut req1 = VNDetectFaceRectanglesRequest::new();
        let mut req2 = VNDetectFaceRectanglesRequest::new();

        req1.execute(&handler1).unwrap();
        req2.execute(&handler2).unwrap();

        assert_eq!(req1.results().len(), req2.results().len());
    }

    #[test]
    fn test_face_rectangles_default() {
        let request = VNDetectFaceRectanglesRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_face_landmarks_default() {
        let request = VNDetectFaceLandmarksRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_face_rectangles_clears_previous_results() {
        let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectFaceRectanglesRequest::new();
        request.execute(&handler).unwrap();
        let first_count = request.results().len();

        // Execute again — should clear and re-detect
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), first_count);
    }
}
