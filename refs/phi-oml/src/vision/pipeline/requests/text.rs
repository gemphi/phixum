//! Text recognition and text rectangle detection requests.
//!
//! Provides [`VNRecognizeTextRequest`] for OCR text recognition with
//! configurable speed/accuracy tradeoff, and [`VNDetectTextRectanglesRequest`]
//! for detecting text block regions without performing character recognition.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, BoundingBox, ObservationPayload, RecognitionLevel, VNObservation,
    VNRequest, VNRequestHandler,
};

#[cfg(test)]
use crate::vision::pipeline::ImageTensor;

// ─── VNRecognizeTextRequest ─────────────────────────────────────────────────

/// Performs OCR text recognition on an image.
///
/// Returns observations containing recognized text strings with confidence
/// scores and bounding boxes for each detected text region.
///
/// # Recognition Levels
///
/// - [`RecognitionLevel::Fast`] — Optimized for speed with lower accuracy.
/// - [`RecognitionLevel::Accurate`] — Optimized for quality with higher accuracy.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::{VNRequestHandler, ImageTensor, RecognitionLevel};
/// use phi_oml::vision::pipeline::requests::VNRecognizeTextRequest;
///
/// let image = ImageTensor::zeros(vec![3, 224, 224]);
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNRecognizeTextRequest::new(RecognitionLevel::Accurate);
/// request.execute(&handler).unwrap();
/// let results = request.results();
/// ```
#[derive(Debug)]
pub struct VNRecognizeTextRequest {
    /// The recognition level controlling speed/accuracy tradeoff.
    pub recognition_level: RecognitionLevel,
    /// Observations produced by the most recent execution.
    observations: Vec<VNObservation>,
}

impl VNRecognizeTextRequest {
    /// Creates a new text recognition request with the specified recognition level.
    pub fn new(recognition_level: RecognitionLevel) -> Self {
        Self {
            recognition_level,
            observations: Vec::new(),
        }
    }

    /// Creates a new text recognition request with fast recognition level.
    pub fn fast() -> Self {
        Self::new(RecognitionLevel::Fast)
    }

    /// Creates a new text recognition request with accurate recognition level.
    pub fn accurate() -> Self {
        Self::new(RecognitionLevel::Accurate)
    }

    /// Returns the configured recognition level.
    pub fn recognition_level(&self) -> RecognitionLevel {
        self.recognition_level
    }
}

impl VNRequest for VNRecognizeTextRequest {
    /// Execute text recognition against the handler's image.
    ///
    /// In this simplified implementation, the request simulates OCR by
    /// analyzing the image tensor. Returns an empty observation list when
    /// no text is detected (simulated by checking if the image has
    /// sufficient content variation).
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let image = handler.image();
        let shape = image.shape();

        // Validate image has at least 2 spatial dimensions
        if shape.len() < 2 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "VNRecognizeTextRequest::execute".to_string(),
                message: "Image must have at least 2 dimensions for text recognition".to_string(),
            });
        }

        // Simplified detection: analyze image data for non-zero content.
        // In a real implementation this would run an OCR model.
        // Returns empty observations when no text is detected (all zeros).
        let data = image.data();
        let has_content = data.iter().any(|&v| v != 0.0);

        if !has_content {
            // No text detected — return empty observation list without error
            return Ok(());
        }

        // Simulate detected text based on recognition level.
        // Fast mode produces fewer, lower-confidence results.
        // Accurate mode produces more detailed results.
        let confidence = match self.recognition_level {
            RecognitionLevel::Fast => 0.75,
            RecognitionLevel::Accurate => 0.92,
        };

        self.observations.push(VNObservation {
            confidence,
            uuid: next_observation_id(),
            payload: ObservationPayload::RecognizedText {
                text: "detected text".to_string(),
                bounding_box: BoundingBox::new(0.5, 0.5, 0.4, 0.1),
            },
        });

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNDetectTextRectanglesRequest ──────────────────────────────────────────

/// Detects regions containing text and returns bounding boxes for each text
/// block without performing character recognition.
///
/// Unlike [`VNRecognizeTextRequest`], this request only locates text regions
/// without decoding the actual characters. It is faster and useful when only
/// the position of text blocks is needed.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::{VNRequestHandler, ImageTensor};
/// use phi_oml::vision::pipeline::requests::VNDetectTextRectanglesRequest;
///
/// let image = ImageTensor::zeros(vec![3, 224, 224]);
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNDetectTextRectanglesRequest::new();
/// request.execute(&handler).unwrap();
/// let results = request.results();
/// ```
#[derive(Debug)]
pub struct VNDetectTextRectanglesRequest {
    /// Observations produced by the most recent execution.
    observations: Vec<VNObservation>,
}

impl VNDetectTextRectanglesRequest {
    /// Creates a new text rectangle detection request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectTextRectanglesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectTextRectanglesRequest {
    /// Execute text rectangle detection against the handler's image.
    ///
    /// Returns bounding boxes for detected text regions. Returns an empty
    /// observation list when no text regions are found.
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let image = handler.image();
        let shape = image.shape();

        // Validate image has at least 2 spatial dimensions
        if shape.len() < 2 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "VNDetectTextRectanglesRequest::execute".to_string(),
                message: "Image must have at least 2 dimensions for text detection".to_string(),
            });
        }

        // Simplified detection: check for non-zero content.
        let data = image.data();
        let has_content = data.iter().any(|&v| v != 0.0);

        if !has_content {
            // No text regions detected — return empty observation list
            return Ok(());
        }

        // Simulate a detected text rectangle region.
        self.observations.push(VNObservation {
            confidence: 0.88,
            uuid: next_observation_id(),
            payload: ObservationPayload::TextRectangle {
                bounding_box: BoundingBox::new(0.5, 0.5, 0.6, 0.15),
            },
        });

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
    fn test_recognize_text_fast_no_content() {
        let image = ImageTensor::zeros(vec![3, 64, 64]);
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNRecognizeTextRequest::fast();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert!(request.results().is_empty(), "Should return empty when no text detected");
    }

    #[test]
    fn test_recognize_text_accurate_no_content() {
        let image = ImageTensor::zeros(vec![3, 64, 64]);
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNRecognizeTextRequest::accurate();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_recognize_text_fast_with_content() {
        let mut data = vec![0.0f32; 3 * 64 * 64];
        data[100] = 1.0; // Non-zero content simulates text presence
        let image = ImageTensor::new(data, vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNRecognizeTextRequest::fast();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert_eq!(request.results().len(), 1);

        let obs = &request.results()[0];
        assert_eq!(obs.confidence, 0.75);
        match &obs.payload {
            ObservationPayload::RecognizedText { text, bounding_box } => {
                assert!(!text.is_empty());
                assert!(bounding_box.width > 0.0);
                assert!(bounding_box.height > 0.0);
            }
            _ => panic!("Expected RecognizedText payload"),
        }
    }

    #[test]
    fn test_recognize_text_accurate_with_content() {
        let mut data = vec![0.0f32; 3 * 64 * 64];
        data[50] = 0.8;
        let image = ImageTensor::new(data, vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNRecognizeTextRequest::accurate();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert_eq!(request.results().len(), 1);

        let obs = &request.results()[0];
        assert_eq!(obs.confidence, 0.92);
        match &obs.payload {
            ObservationPayload::RecognizedText { text, .. } => {
                assert!(!text.is_empty());
            }
            _ => panic!("Expected RecognizedText payload"),
        }
    }

    #[test]
    fn test_recognize_text_recognition_level_accessor() {
        let request = VNRecognizeTextRequest::fast();
        assert_eq!(request.recognition_level(), RecognitionLevel::Fast);

        let request = VNRecognizeTextRequest::accurate();
        assert_eq!(request.recognition_level(), RecognitionLevel::Accurate);
    }

    #[test]
    fn test_recognize_text_clears_previous_results() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 1.0;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNRecognizeTextRequest::accurate();

        // Execute twice — results should be from the latest execution only
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_detect_text_rectangles_no_content() {
        let image = ImageTensor::zeros(vec![3, 128, 128]);
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectTextRectanglesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert!(request.results().is_empty(), "Should return empty when no text regions found");
    }

    #[test]
    fn test_detect_text_rectangles_with_content() {
        let mut data = vec![0.0f32; 3 * 64 * 64];
        data[200] = 0.5;
        let image = ImageTensor::new(data, vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectTextRectanglesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert_eq!(request.results().len(), 1);

        let obs = &request.results()[0];
        assert!(obs.confidence > 0.0 && obs.confidence <= 1.0);
        match &obs.payload {
            ObservationPayload::TextRectangle { bounding_box } => {
                assert!(bounding_box.width > 0.0);
                assert!(bounding_box.height > 0.0);
            }
            _ => panic!("Expected TextRectangle payload"),
        }
    }

    #[test]
    fn test_detect_text_rectangles_default() {
        let request = VNDetectTextRectanglesRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_recognize_text_invalid_dimensions() {
        // 1D image should fail
        let image = ImageTensor::new(vec![1.0; 10], vec![10]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNRecognizeTextRequest::fast();

        let result = request.execute(&handler);
        assert!(result.is_err());
    }
}
