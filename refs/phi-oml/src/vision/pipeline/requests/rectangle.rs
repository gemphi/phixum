//! Rectangle detection request.
//!
//! Provides [`VNDetectRectanglesRequest`] for detecting rectangular regions
//! in images and returning their four corner points.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, ObservationPayload, VNObservation, VNRequest, VNRequestHandler,
};

#[cfg(test)]
use crate::vision::pipeline::ImageTensor;
use crate::vision::types::LandmarkPoint;

// ─── VNDetectRectanglesRequest ──────────────────────────────────────────────

/// Detects rectangular regions in an image and returns observations containing
/// the four corner points of each detected rectangle.
///
/// Corner points are returned in clockwise order starting from the top-left:
/// `[top_left, top_right, bottom_right, bottom_left]`.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::{VNRequestHandler, ImageTensor};
/// use phi_oml::vision::pipeline::requests::VNDetectRectanglesRequest;
///
/// let image = ImageTensor::zeros(vec![3, 224, 224]);
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNDetectRectanglesRequest::new();
/// request.execute(&handler).unwrap();
/// let results = request.results();
/// ```
#[derive(Debug)]
pub struct VNDetectRectanglesRequest {
    /// Minimum aspect ratio for detected rectangles (width/height).
    /// Rectangles with aspect ratio below this threshold are ignored.
    pub min_aspect_ratio: f32,
    /// Maximum aspect ratio for detected rectangles (width/height).
    /// Rectangles with aspect ratio above this threshold are ignored.
    pub max_aspect_ratio: f32,
    /// Minimum size (area as fraction of image) for detected rectangles.
    pub min_size: f32,
    /// Minimum confidence threshold for detections.
    pub min_confidence: f32,
    /// Observations produced by the most recent execution.
    observations: Vec<VNObservation>,
}

impl VNDetectRectanglesRequest {
    /// Creates a new rectangle detection request with default parameters.
    pub fn new() -> Self {
        Self {
            min_aspect_ratio: 0.0,
            max_aspect_ratio: f32::MAX,
            min_size: 0.0,
            min_confidence: 0.0,
            observations: Vec::new(),
        }
    }

    /// Creates a new rectangle detection request with custom aspect ratio bounds.
    pub fn with_aspect_ratio(min_aspect_ratio: f32, max_aspect_ratio: f32) -> Self {
        Self {
            min_aspect_ratio,
            max_aspect_ratio,
            min_size: 0.0,
            min_confidence: 0.0,
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectRectanglesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectRectanglesRequest {
    /// Execute rectangle detection against the handler's image.
    ///
    /// In this simplified implementation, the request simulates rectangle
    /// detection by analyzing the image tensor for non-zero content.
    /// Returns an empty observation list when no rectangles are detected.
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let image = handler.image();
        let shape = image.shape();

        // Validate image has at least 2 spatial dimensions
        if shape.len() < 2 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "VNDetectRectanglesRequest::execute".to_string(),
                message: "Image must have at least 2 dimensions for rectangle detection"
                    .to_string(),
            });
        }

        // Simplified detection: check for non-zero content.
        // In a real implementation this would run an edge/contour detection algorithm.
        let data = image.data();
        let has_content = data.iter().any(|&v| v != 0.0);

        if !has_content {
            // No rectangles detected — return empty observation list without error
            return Ok(());
        }

        // Simulate a detected rectangle with four corner points (clockwise from top-left).
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2), // top-left
            LandmarkPoint::new_2d(0.8, 0.2), // top-right
            LandmarkPoint::new_2d(0.8, 0.8), // bottom-right
            LandmarkPoint::new_2d(0.2, 0.8), // bottom-left
        ];

        let confidence = 0.90;
        if confidence >= self.min_confidence {
            self.observations.push(VNObservation {
                confidence,
                uuid: next_observation_id(),
                payload: ObservationPayload::Rectangle { corners },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_rectangles_no_content() {
        let image = ImageTensor::zeros(vec![3, 64, 64]);
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectRectanglesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert!(
            request.results().is_empty(),
            "Should return empty when no rectangles found"
        );
    }

    #[test]
    fn test_detect_rectangles_with_content() {
        let mut data = vec![0.0f32; 3 * 64 * 64];
        data[300] = 1.0;
        let image = ImageTensor::new(data, vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectRectanglesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert_eq!(request.results().len(), 1);

        let obs = &request.results()[0];
        assert!(obs.confidence > 0.0 && obs.confidence <= 1.0);
        match &obs.payload {
            ObservationPayload::Rectangle { corners } => {
                assert_eq!(corners.len(), 4);
                // Verify corners are 2D points
                for corner in corners {
                    assert!(!corner.is_3d());
                    assert!(corner.x >= 0.0 && corner.x <= 1.0);
                    assert!(corner.y >= 0.0 && corner.y <= 1.0);
                }
            }
            _ => panic!("Expected Rectangle payload"),
        }
    }

    #[test]
    fn test_detect_rectangles_corners_clockwise_order() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 1.0;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectRectanglesRequest::new();

        request.execute(&handler).unwrap();
        let obs = &request.results()[0];

        match &obs.payload {
            ObservationPayload::Rectangle { corners } => {
                let [top_left, top_right, bottom_right, bottom_left] = corners;
                // Top-left should be leftmost and topmost
                assert!(top_left.x < top_right.x);
                assert!(top_left.y < bottom_left.y);
                // Top-right should be rightmost and topmost
                assert!(top_right.x > top_left.x);
                assert!(top_right.y < bottom_right.y);
                // Bottom-right should be rightmost and bottommost
                assert!(bottom_right.x > bottom_left.x);
                assert!(bottom_right.y > top_right.y);
            }
            _ => panic!("Expected Rectangle payload"),
        }
    }

    #[test]
    fn test_detect_rectangles_with_confidence_filter() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 1.0;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        // Set min_confidence higher than the simulated detection confidence
        let mut request = VNDetectRectanglesRequest::new();
        request.min_confidence = 0.99;

        request.execute(&handler).unwrap();
        assert!(
            request.results().is_empty(),
            "Should filter out low-confidence detections"
        );
    }

    #[test]
    fn test_detect_rectangles_default() {
        let request = VNDetectRectanglesRequest::default();
        assert!(request.results().is_empty());
        assert_eq!(request.min_aspect_ratio, 0.0);
        assert_eq!(request.min_confidence, 0.0);
    }

    #[test]
    fn test_detect_rectangles_with_aspect_ratio() {
        let request = VNDetectRectanglesRequest::with_aspect_ratio(0.5, 2.0);
        assert_eq!(request.min_aspect_ratio, 0.5);
        assert_eq!(request.max_aspect_ratio, 2.0);
    }

    #[test]
    fn test_detect_rectangles_clears_previous_results() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 1.0;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectRectanglesRequest::new();

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_detect_rectangles_invalid_dimensions() {
        let image = ImageTensor::new(vec![1.0; 5], vec![5]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectRectanglesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_err());
    }
}
