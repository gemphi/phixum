//! Image classification request.
//!
//! Provides a Vision request for classifying images into labeled categories,
//! matching Apple's VNClassifyImageRequest pattern. Returns observations
//! containing (label, confidence) pairs for the top-k predicted categories.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, ObservationPayload, VNObservation, VNRequest, VNRequestHandler,
};

// ─── Constants ──────────────────────────────────────────────────────────────

/// Default number of top categories to return.
const DEFAULT_TOP_K: usize = 5;

/// Simulated category labels for classification.
const CATEGORY_LABELS: &[&str] = &[
    "outdoor", "indoor", "nature", "urban", "animal",
    "person", "food", "vehicle", "building", "landscape",
];

// ─── VNClassifyImageRequest ─────────────────────────────────────────────────

/// Classifies an image and returns observations containing (label, confidence)
/// pairs for the top-k predicted categories.
///
/// The request analyzes the image content and produces multiple `VNObservation`
/// instances, each with an `ImageClassification` payload containing a predicted
/// label. Observations are sorted by descending confidence.
///
/// # Configuration
///
/// - `top_k`: Maximum number of classification results to return (default: 5)
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNClassifyImageRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
///
/// let image = ImageTensor::new(vec![0.5; 3 * 224 * 224], vec![3, 224, 224]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNClassifyImageRequest::new();
/// request.execute(&handler).unwrap();
/// // Results contain top-k (label, confidence) observations
/// for obs in request.results() {
///     println!("Label: {:?}, Confidence: {}", obs.payload, obs.confidence);
/// }
/// ```
#[derive(Debug, Clone)]
pub struct VNClassifyImageRequest {
    /// Maximum number of top categories to return.
    top_k: usize,
    observations: Vec<VNObservation>,
}

impl VNClassifyImageRequest {
    /// Creates a new image classification request with default top-k (5).
    pub fn new() -> Self {
        Self {
            top_k: DEFAULT_TOP_K,
            observations: Vec::new(),
        }
    }

    /// Creates a new image classification request with a custom top-k value.
    pub fn with_top_k(top_k: usize) -> Self {
        Self {
            top_k: top_k.max(1),
            observations: Vec::new(),
        }
    }

    /// Returns the configured top-k value.
    pub fn top_k(&self) -> usize {
        self.top_k
    }
}

impl Default for VNClassifyImageRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNClassifyImageRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let data = handler.image().data();

        // Generate deterministic classification scores based on image content.
        let mut scores: Vec<(usize, f32)> = CATEGORY_LABELS
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let score = compute_category_score(data, i);
                (i, score)
            })
            .collect();

        // Sort by descending confidence.
        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Take top-k results.
        let count = self.top_k.min(scores.len());
        for &(label_idx, confidence) in scores.iter().take(count) {
            self.observations.push(VNObservation {
                confidence,
                uuid: next_observation_id(),
                payload: ObservationPayload::ImageClassification {
                    label: CATEGORY_LABELS[label_idx].to_string(),
                },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Compute a deterministic classification score for a category based on image data.
///
/// Uses a simple hash-like computation over sampled pixel values to produce
/// a confidence score in [0.0, 1.0] for the given category index.
fn compute_category_score(data: &[f32], category_index: usize) -> f32 {
    if data.is_empty() {
        return 0.1;
    }

    let sample_step = (data.len() / 32).max(1);
    let offset = category_index * 7;

    let mut sum: f32 = 0.0;
    let mut count = 0;
    for (i, &val) in data.iter().step_by(sample_step).enumerate() {
        sum += val * ((i + offset) as f32 * 0.1).sin().abs();
        count += 1;
    }

    let raw = if count > 0 { sum / count as f32 } else { 0.1 };

    // Normalize to [0.0, 1.0] range
    (raw.abs()).min(1.0).max(0.0)
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vision::pipeline::ImageTensor;

    #[test]
    fn test_classify_image_returns_top_k_results() {
        let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNClassifyImageRequest::new();
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), DEFAULT_TOP_K);
    }

    #[test]
    fn test_classify_image_custom_top_k() {
        let image = ImageTensor::new(vec![0.7; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNClassifyImageRequest::with_top_k(3);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 3);
    }

    #[test]
    fn test_classify_image_results_sorted_by_confidence() {
        let image = ImageTensor::new(vec![0.3; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNClassifyImageRequest::new();
        request.execute(&handler).unwrap();

        let results = request.results();
        for i in 1..results.len() {
            assert!(
                results[i - 1].confidence >= results[i].confidence,
                "Results should be sorted by descending confidence"
            );
        }
    }

    #[test]
    fn test_classify_image_confidence_bounds() {
        let image = ImageTensor::new(vec![0.9; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNClassifyImageRequest::new();
        request.execute(&handler).unwrap();

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
            match &obs.payload {
                ObservationPayload::ImageClassification { label } => {
                    assert!(!label.is_empty());
                }
                _ => panic!("Expected ImageClassification payload"),
            }
        }
    }

    #[test]
    fn test_classify_image_clears_previous_results() {
        let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNClassifyImageRequest::new();
        request.execute(&handler).unwrap();
        let first_count = request.results().len();

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), first_count);
    }

    #[test]
    fn test_classify_image_deterministic() {
        let data = vec![0.42; 3 * 64 * 64];
        let image1 = ImageTensor::new(data.clone(), vec![3, 64, 64]).unwrap();
        let image2 = ImageTensor::new(data, vec![3, 64, 64]).unwrap();

        let handler1 = VNRequestHandler::new(image1).unwrap();
        let handler2 = VNRequestHandler::new(image2).unwrap();

        let mut req1 = VNClassifyImageRequest::new();
        let mut req2 = VNClassifyImageRequest::new();

        req1.execute(&handler1).unwrap();
        req2.execute(&handler2).unwrap();

        assert_eq!(req1.results().len(), req2.results().len());
        for (a, b) in req1.results().iter().zip(req2.results().iter()) {
            assert_eq!(a.confidence, b.confidence);
        }
    }

    #[test]
    fn test_classify_image_default() {
        let request = VNClassifyImageRequest::default();
        assert!(request.results().is_empty());
        assert_eq!(request.top_k(), DEFAULT_TOP_K);
    }

    #[test]
    fn test_classify_image_top_k_minimum_one() {
        let request = VNClassifyImageRequest::with_top_k(0);
        assert_eq!(request.top_k(), 1);
    }
}
