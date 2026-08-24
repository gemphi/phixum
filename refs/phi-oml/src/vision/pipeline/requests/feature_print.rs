//! Image feature print extraction request.
//!
//! Provides a Vision request for extracting fixed-length embedding vectors
//! (feature prints) from images, matching Apple's VNGenerateImageFeaturePrintRequest
//! pattern. The resulting embeddings are suitable for computing image similarity
//! via cosine distance.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, ImageTensor, ObservationPayload, VNObservation, VNRequest,
    VNRequestHandler,
};

// ─── Constants ──────────────────────────────────────────────────────────────

/// Default embedding dimension for the feature print vector.
const DEFAULT_EMBEDDING_DIM: usize = 128;

// ─── VNGenerateImageFeaturePrintRequest ─────────────────────────────────────

/// Extracts a fixed-length embedding vector (feature print) from an image.
///
/// The resulting embedding is suitable for computing image similarity via
/// cosine distance. Identical images produce feature vectors with cosine
/// similarity of 1.0 (within floating-point tolerance).
///
/// # Configuration
///
/// - `embedding_dim`: Length of the output embedding vector (default: 128)
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNGenerateImageFeaturePrintRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
///
/// let image = ImageTensor::new(vec![0.5; 3 * 224 * 224], vec![3, 224, 224]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNGenerateImageFeaturePrintRequest::new();
/// request.execute(&handler).unwrap();
/// // Result contains a feature print embedding tensor
/// ```
#[derive(Debug, Clone)]
pub struct VNGenerateImageFeaturePrintRequest {
    /// Dimension of the output embedding vector.
    embedding_dim: usize,
    observations: Vec<VNObservation>,
}

impl VNGenerateImageFeaturePrintRequest {
    /// Creates a new feature print request with default embedding dimension (128).
    pub fn new() -> Self {
        Self {
            embedding_dim: DEFAULT_EMBEDDING_DIM,
            observations: Vec::new(),
        }
    }

    /// Creates a new feature print request with a custom embedding dimension.
    pub fn with_embedding_dim(embedding_dim: usize) -> Self {
        Self {
            embedding_dim: embedding_dim.max(1),
            observations: Vec::new(),
        }
    }

    /// Returns the configured embedding dimension.
    pub fn embedding_dim(&self) -> usize {
        self.embedding_dim
    }
}

impl Default for VNGenerateImageFeaturePrintRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNGenerateImageFeaturePrintRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let data = handler.image().data();
        let embedding = compute_feature_embedding(data, self.embedding_dim);

        // Normalize the embedding to unit length for cosine similarity.
        let normalized = normalize_vector(&embedding);

        let embedding_tensor =
            ImageTensor::new(normalized, vec![self.embedding_dim]).map_err(|_| {
                PhiMlError::Runtime {
                    operation: "VNGenerateImageFeaturePrintRequest::execute".to_string(),
                    cause: "Failed to create embedding tensor".to_string(),
                }
            })?;

        self.observations.push(VNObservation {
            confidence: 1.0,
            uuid: next_observation_id(),
            payload: ObservationPayload::FeaturePrint {
                embedding: embedding_tensor,
            },
        });

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Compute a deterministic feature embedding from image data.
///
/// Uses a simple projection of sampled pixel values into the embedding space.
/// The same image data always produces the same embedding, ensuring that
/// identical images yield cosine similarity of 1.0.
fn compute_feature_embedding(data: &[f32], embedding_dim: usize) -> Vec<f32> {
    let mut embedding = vec![0.0f32; embedding_dim];

    if data.is_empty() {
        return embedding;
    }

    // Project image data into embedding dimensions using deterministic sampling.
    for (dim_idx, slot) in embedding.iter_mut().enumerate() {
        let mut sum: f32 = 0.0;
        let mut count: usize = 0;

        // Sample pixels with a stride based on the dimension index.
        let stride = ((dim_idx + 1) * 3).min(data.len()).max(1);
        let offset = dim_idx % data.len();

        let mut idx = offset;
        while idx < data.len() {
            sum += data[idx] * ((dim_idx as f32 + 1.0) * 0.1).cos();
            count += 1;
            idx += stride;
        }

        *slot = if count > 0 {
            sum / count as f32
        } else {
            0.0
        };
    }

    embedding
}

/// Normalize a vector to unit length (L2 normalization).
///
/// If the vector has zero magnitude, returns the original vector unchanged.
fn normalize_vector(v: &[f32]) -> Vec<f32> {
    let magnitude: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();

    if magnitude < 1e-10 {
        return v.to_vec();
    }

    v.iter().map(|x| x / magnitude).collect()
}

/// Compute cosine similarity between two vectors.
///
/// Returns a value in [-1.0, 1.0] where 1.0 indicates identical direction.
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }

    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if mag_a < 1e-10 || mag_b < 1e-10 {
        return 0.0;
    }

    dot / (mag_a * mag_b)
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_print_produces_observation() {
        let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateImageFeaturePrintRequest::new();
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        assert_eq!(request.results()[0].confidence, 1.0);
    }

    #[test]
    fn test_feature_print_embedding_shape() {
        let image = ImageTensor::new(vec![0.3; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateImageFeaturePrintRequest::new();
        request.execute(&handler).unwrap();

        match &request.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => {
                assert_eq!(embedding.shape(), &[DEFAULT_EMBEDDING_DIM]);
                assert_eq!(embedding.data().len(), DEFAULT_EMBEDDING_DIM);
            }
            _ => panic!("Expected FeaturePrint payload"),
        }
    }

    #[test]
    fn test_feature_print_custom_embedding_dim() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateImageFeaturePrintRequest::with_embedding_dim(64);
        request.execute(&handler).unwrap();

        match &request.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => {
                assert_eq!(embedding.shape(), &[64]);
            }
            _ => panic!("Expected FeaturePrint payload"),
        }
    }

    #[test]
    fn test_feature_print_identical_images_cosine_similarity() {
        let data = vec![0.42; 3 * 64 * 64];
        let image1 = ImageTensor::new(data.clone(), vec![3, 64, 64]).unwrap();
        let image2 = ImageTensor::new(data, vec![3, 64, 64]).unwrap();

        let handler1 = VNRequestHandler::new(image1).unwrap();
        let handler2 = VNRequestHandler::new(image2).unwrap();

        let mut req1 = VNGenerateImageFeaturePrintRequest::new();
        let mut req2 = VNGenerateImageFeaturePrintRequest::new();

        req1.execute(&handler1).unwrap();
        req2.execute(&handler2).unwrap();

        let emb1 = match &req1.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => embedding.data(),
            _ => panic!("Expected FeaturePrint payload"),
        };
        let emb2 = match &req2.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => embedding.data(),
            _ => panic!("Expected FeaturePrint payload"),
        };

        let similarity = cosine_similarity(emb1, emb2);
        assert!(
            (similarity - 1.0).abs() < 1e-5,
            "Identical images should have cosine similarity of 1.0, got {}",
            similarity
        );
    }

    #[test]
    fn test_feature_print_normalized_embedding() {
        let image = ImageTensor::new(vec![0.7; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateImageFeaturePrintRequest::new();
        request.execute(&handler).unwrap();

        match &request.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => {
                // Verify the embedding is unit-normalized.
                let magnitude: f32 = embedding.data().iter().map(|x| x * x).sum::<f32>().sqrt();
                assert!(
                    (magnitude - 1.0).abs() < 1e-5,
                    "Embedding should be unit-normalized, got magnitude {}",
                    magnitude
                );
            }
            _ => panic!("Expected FeaturePrint payload"),
        }
    }

    #[test]
    fn test_feature_print_clears_previous_results() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGenerateImageFeaturePrintRequest::new();
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_feature_print_default() {
        let request = VNGenerateImageFeaturePrintRequest::default();
        assert!(request.results().is_empty());
        assert_eq!(request.embedding_dim(), DEFAULT_EMBEDDING_DIM);
    }

    #[test]
    fn test_cosine_similarity_identical_vectors() {
        let v = vec![1.0, 2.0, 3.0];
        let sim = cosine_similarity(&v, &v);
        assert!((sim - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_orthogonal_vectors() {
        let a = vec![1.0, 0.0];
        let b = vec![0.0, 1.0];
        let sim = cosine_similarity(&a, &b);
        assert!(sim.abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_opposite_vectors() {
        let a = vec![1.0, 0.0];
        let b = vec![-1.0, 0.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim + 1.0).abs() < 1e-6);
    }
}
