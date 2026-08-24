//! Image feature extraction via deterministic hash-based projection.
//!
//! Provides `ImageFeaturePrint` — a pre-trained feature extractor that converts
//! images (as `ImageTensor`) into fixed-length embedding vectors. Since we operate
//! in a platform-agnostic context without actual ONNX models, this implementation
//! uses a deterministic hash-based projection to produce consistent embeddings.
//!
//! # Feature Extraction Approach
//!
//! The extractor:
//! 1. Resizes the input image to the expected spatial dimensions if they don't match
//! 2. Projects pixel data through a deterministic hash-based linear projection
//! 3. Normalizes the output embedding to unit length
//!
//! # Example
//!
//! ```ignore
//! use phi_oml::vision::feature_print::ImageFeaturePrint;
//! use phi_oml::vision::pipeline::ImageTensor;
//! use phi_oml::pipeline::TransformerProtocol;
//!
//! let extractor = ImageFeaturePrint::new(512, (224, 224));
//! let image = ImageTensor::new(vec![0.5; 3 * 224 * 224], vec![3, 224, 224]).unwrap();
//! let embedding = extractor.transform(image).unwrap();
//! assert_eq!(embedding.shape(), &[512]);
//! ```

use crate::error::PhiMlError;
use crate::pipeline::TransformerProtocol;
use crate::vision::pipeline::ImageTensor;

// ─── ImageFeaturePrint ──────────────────────────────────────────────────────

/// A pre-trained feature extractor that converts images into fixed-length
/// embedding vectors.
///
/// Implements [`TransformerProtocol`] with `Input = ImageTensor` and
/// `Output = ImageTensor` (where the output is a 1D embedding tensor of
/// shape `[embedding_dim]`).
///
/// # Configuration
///
/// - `embedding_dim` — the length of the output embedding vector (default: 512)
/// - `expected_input_size` — the expected (height, width) spatial dimensions;
///   inputs with different spatial dimensions are resized automatically
///
/// # Error Handling
///
/// Returns `PhiMlError::InvalidDimensions` if the input tensor does not have
/// at least 3 dimensions (channels, height, width).
#[derive(Debug, Clone)]
pub struct ImageFeaturePrint {
    /// Dimensionality of the output embedding vector.
    embedding_dim: usize,
    /// Expected spatial dimensions (height, width) for the input image.
    expected_input_size: (usize, usize),
}

impl ImageFeaturePrint {
    /// Creates a new `ImageFeaturePrint` extractor with the given embedding
    /// dimension and expected input spatial size.
    ///
    /// # Arguments
    ///
    /// * `embedding_dim` — Length of the output embedding vector.
    /// * `expected_input_size` — Expected (height, width) of input images.
    ///   Images with different spatial dimensions will be resized.
    pub fn new(embedding_dim: usize, expected_input_size: (usize, usize)) -> Self {
        Self {
            embedding_dim,
            expected_input_size,
        }
    }

    /// Creates a new `ImageFeaturePrint` with default settings:
    /// - embedding_dim: 512
    /// - expected_input_size: (224, 224)
    pub fn default_config() -> Self {
        Self {
            embedding_dim: 512,
            expected_input_size: (224, 224),
        }
    }

    /// Returns the embedding dimension.
    pub fn embedding_dim(&self) -> usize {
        self.embedding_dim
    }

    /// Returns the expected input spatial size (height, width).
    pub fn expected_input_size(&self) -> (usize, usize) {
        self.expected_input_size
    }

    /// Resizes image data from (channels, src_h, src_w) to (channels, dst_h, dst_w)
    /// using bilinear interpolation.
    fn resize_image(
        data: &[f32],
        channels: usize,
        src_h: usize,
        src_w: usize,
        dst_h: usize,
        dst_w: usize,
    ) -> Vec<f32> {
        let mut resized = vec![0.0f32; channels * dst_h * dst_w];

        for c in 0..channels {
            for dy in 0..dst_h {
                for dx in 0..dst_w {
                    // Map destination pixel to source coordinates
                    let src_y = if dst_h > 1 {
                        dy as f32 * (src_h - 1) as f32 / (dst_h - 1) as f32
                    } else {
                        0.0
                    };
                    let src_x = if dst_w > 1 {
                        dx as f32 * (src_w - 1) as f32 / (dst_w - 1) as f32
                    } else {
                        0.0
                    };

                    // Bilinear interpolation
                    let y0 = src_y.floor() as usize;
                    let y1 = (y0 + 1).min(src_h - 1);
                    let x0 = src_x.floor() as usize;
                    let x1 = (x0 + 1).min(src_w - 1);

                    let fy = src_y - y0 as f32;
                    let fx = src_x - x0 as f32;

                    let idx = |ch: usize, y: usize, x: usize| ch * src_h * src_w + y * src_w + x;

                    let v00 = data[idx(c, y0, x0)];
                    let v01 = data[idx(c, y0, x1)];
                    let v10 = data[idx(c, y1, x0)];
                    let v11 = data[idx(c, y1, x1)];

                    let value = v00 * (1.0 - fy) * (1.0 - fx)
                        + v01 * (1.0 - fy) * fx
                        + v10 * fy * (1.0 - fx)
                        + v11 * fy * fx;

                    resized[c * dst_h * dst_w + dy * dst_w + dx] = value;
                }
            }
        }

        resized
    }

    /// Extracts a fixed-length embedding from image data using deterministic
    /// hash-based projection.
    ///
    /// The projection uses a seeded pseudo-random weight matrix to project
    /// the flattened image data into the embedding space, then L2-normalizes
    /// the result.
    fn extract_embedding(&self, data: &[f32]) -> Vec<f32> {
        let mut embedding = vec![0.0f32; self.embedding_dim];

        // Deterministic hash-based projection:
        // For each embedding dimension, compute a weighted sum of input pixels
        // using a deterministic pseudo-random weight derived from the dimension index.
        for i in 0..self.embedding_dim {
            let mut sum = 0.0f64;
            // Use a stride-based sampling to keep computation bounded
            let stride = (data.len() / 256).max(1);
            let mut sample_count = 0u32;

            for (j, &pixel) in data.iter().step_by(stride).enumerate() {
                // Deterministic weight from hash of (embedding_dim_index, pixel_index)
                let hash = Self::deterministic_hash(i as u64, j as u64);
                let weight = (hash as f64 / u64::MAX as f64) * 2.0 - 1.0; // [-1, 1]
                sum += pixel as f64 * weight;
                sample_count += 1;
            }

            if sample_count > 0 {
                embedding[i] = (sum / sample_count as f64) as f32;
            }
        }

        // L2 normalize the embedding
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 1e-8 {
            for val in &mut embedding {
                *val /= norm;
            }
        }

        embedding
    }

    /// Simple deterministic hash function combining two u64 values.
    /// Produces consistent results across runs for the same inputs.
    fn deterministic_hash(a: u64, b: u64) -> u64 {
        // FNV-1a inspired mixing
        let mut hash: u64 = 0xcbf29ce484222325;
        let bytes_a = a.to_le_bytes();
        let bytes_b = b.to_le_bytes();
        for &byte in bytes_a.iter().chain(bytes_b.iter()) {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }
}

impl TransformerProtocol for ImageFeaturePrint {
    type Input = ImageTensor;
    type Output = ImageTensor;

    /// Transforms an input image tensor into a fixed-length embedding vector.
    ///
    /// The input tensor must have shape `[channels, height, width]`. If the
    /// spatial dimensions don't match `expected_input_size`, the image is
    /// resized using bilinear interpolation before feature extraction.
    ///
    /// # Returns
    ///
    /// An `ImageTensor` of shape `[embedding_dim]` containing the L2-normalized
    /// embedding vector.
    ///
    /// # Errors
    ///
    /// - `PhiMlError::InvalidDimensions` if the input tensor has fewer than 3 dimensions
    fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
        let shape = input.shape();

        // Validate input has at least 3 dimensions [channels, height, width]
        if shape.len() < 3 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "ImageFeaturePrint::transform".to_string(),
                message: format!(
                    "Expected input tensor with at least 3 dimensions [channels, height, width], got shape {:?}",
                    shape
                ),
            });
        }

        let channels = shape[0];
        let height = shape[1];
        let width = shape[2];

        // Resize if spatial dimensions don't match expected size
        let data = if height != self.expected_input_size.0 || width != self.expected_input_size.1 {
            Self::resize_image(
                input.data(),
                channels,
                height,
                width,
                self.expected_input_size.0,
                self.expected_input_size.1,
            )
        } else {
            input.data().to_vec()
        };

        // Extract embedding
        let embedding = self.extract_embedding(&data);

        // Return as 1D ImageTensor of shape [embedding_dim]
        ImageTensor::new(embedding, vec![self.embedding_dim])
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let fp = ImageFeaturePrint::default_config();
        assert_eq!(fp.embedding_dim(), 512);
        assert_eq!(fp.expected_input_size(), (224, 224));
    }

    #[test]
    fn test_custom_config() {
        let fp = ImageFeaturePrint::new(256, (128, 128));
        assert_eq!(fp.embedding_dim(), 256);
        assert_eq!(fp.expected_input_size(), (128, 128));
    }

    #[test]
    fn test_transform_correct_output_shape() {
        let fp = ImageFeaturePrint::new(64, (32, 32));
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let result = fp.transform(image).unwrap();
        assert_eq!(result.shape(), &[64]);
    }

    #[test]
    fn test_transform_resizes_input() {
        let fp = ImageFeaturePrint::new(64, (32, 32));
        // Input is 3x64x64, should be resized to 3x32x32 before extraction
        let image = ImageTensor::new(vec![0.5; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let result = fp.transform(image).unwrap();
        assert_eq!(result.shape(), &[64]);
    }

    #[test]
    fn test_transform_invalid_dimensions() {
        let fp = ImageFeaturePrint::new(64, (32, 32));
        // Only 2 dimensions — should fail
        let image = ImageTensor::new(vec![0.5; 32 * 32], vec![32, 32]).unwrap();
        let result = fp.transform(image);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InvalidDimensions { operation, message } => {
                assert_eq!(operation, "ImageFeaturePrint::transform");
                assert!(message.contains("at least 3 dimensions"));
            }
            other => panic!("Expected InvalidDimensions, got: {:?}", other),
        }
    }

    #[test]
    fn test_transform_deterministic() {
        let fp = ImageFeaturePrint::new(64, (32, 32));
        let data = vec![0.42; 3 * 32 * 32];
        let image1 = ImageTensor::new(data.clone(), vec![3, 32, 32]).unwrap();
        let image2 = ImageTensor::new(data, vec![3, 32, 32]).unwrap();

        let result1 = fp.transform(image1).unwrap();
        let result2 = fp.transform(image2).unwrap();

        assert_eq!(result1.data(), result2.data());
    }

    #[test]
    fn test_embedding_is_unit_normalized() {
        let fp = ImageFeaturePrint::new(128, (32, 32));
        let image = ImageTensor::new(vec![0.7; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let result = fp.transform(image).unwrap();

        let norm: f32 = result.data().iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!(
            (norm - 1.0).abs() < 1e-5,
            "Embedding should be L2-normalized, got norm = {}",
            norm
        );
    }

    #[test]
    fn test_identical_images_produce_identical_embeddings() {
        let fp = ImageFeaturePrint::new(64, (32, 32));
        let data = vec![0.3; 3 * 32 * 32];
        let img1 = ImageTensor::new(data.clone(), vec![3, 32, 32]).unwrap();
        let img2 = ImageTensor::new(data, vec![3, 32, 32]).unwrap();

        let emb1 = fp.transform(img1).unwrap();
        let emb2 = fp.transform(img2).unwrap();

        // Cosine similarity should be 1.0 for identical images
        let dot: f32 = emb1
            .data()
            .iter()
            .zip(emb2.data().iter())
            .map(|(a, b)| a * b)
            .sum();
        assert!(
            (dot - 1.0).abs() < 1e-5,
            "Cosine similarity of identical images should be 1.0, got {}",
            dot
        );
    }

    #[test]
    fn test_resize_preserves_constant_image() {
        // A constant-value image should remain constant after resize
        let data = vec![0.5f32; 3 * 64 * 64];
        let resized = ImageFeaturePrint::resize_image(&data, 3, 64, 64, 32, 32);
        assert_eq!(resized.len(), 3 * 32 * 32);
        for &val in &resized {
            assert!(
                (val - 0.5).abs() < 1e-5,
                "Constant image should remain constant after resize"
            );
        }
    }

    #[test]
    fn test_different_images_produce_different_embeddings() {
        let fp = ImageFeaturePrint::new(64, (32, 32));
        let img1 = ImageTensor::new(vec![0.1; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let img2 = ImageTensor::new(vec![0.9; 3 * 32 * 32], vec![3, 32, 32]).unwrap();

        let emb1 = fp.transform(img1).unwrap();
        let emb2 = fp.transform(img2).unwrap();

        // Different images should produce different embeddings
        let diff: f32 = emb1
            .data()
            .iter()
            .zip(emb2.data().iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(diff > 0.0, "Different images should produce different embeddings");
    }
}
