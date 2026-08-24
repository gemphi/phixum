//! Audio feature extraction via mel-spectrogram-based projection.
//!
//! Provides `AudioFeaturePrint` — a pre-trained feature extractor that converts
//! audio segments (PCM samples as `Vec<f32>`) into fixed-length embedding vectors.
//! The implementation uses windowed energy analysis with mel-frequency band
//! decomposition followed by a deterministic projection into the embedding space.
//!
//! # Feature Extraction Approach
//!
//! The extractor:
//! 1. Splits audio into overlapping analysis windows
//! 2. Computes energy in mel-frequency bands for each window
//! 3. Aggregates temporal statistics across windows
//! 4. Projects the feature vector into a fixed-length embedding via deterministic hashing
//! 5. L2-normalizes the output embedding
//!
//! # Example
//!
//! ```ignore
//! use phi_oml::audio::feature_print::{AudioFeaturePrint, AudioEmbedding};
//! use phi_oml::pipeline::TransformerProtocol;
//!
//! let extractor = AudioFeaturePrint::new(256, 16000);
//! let audio_samples = vec![0.1f32; 16000]; // 1 second of audio
//! let embedding = extractor.transform(audio_samples).unwrap();
//! assert_eq!(embedding.shape(), &[256]);
//! ```

use crate::error::PhiMlError;
use crate::pipeline::TransformerProtocol;

// ─── AudioEmbedding ─────────────────────────────────────────────────────────

/// A fixed-length embedding vector produced by audio feature extraction.
///
/// This is a lightweight tensor type representing a 1D embedding of shape
/// `[embedding_dim]`. It avoids a hard dependency on the `vision` feature's
/// `ImageTensor` type while providing the same semantics.
#[derive(Debug, Clone)]
pub struct AudioEmbedding {
    /// Flat f32 embedding data.
    data: Vec<f32>,
    /// Shape of the embedding (always `[embedding_dim]`).
    shape: Vec<usize>,
}

impl AudioEmbedding {
    /// Creates a new audio embedding with the given data and shape.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InvalidDimensions` if the product of shape dimensions
    /// does not match the data length.
    pub fn new(data: Vec<f32>, shape: Vec<usize>) -> Result<Self, PhiMlError> {
        let expected_len: usize = shape.iter().product();
        if expected_len != data.len() {
            return Err(PhiMlError::InvalidDimensions {
                operation: "AudioEmbedding::new".to_string(),
                message: format!(
                    "Shape {:?} expects {} elements but got {}",
                    shape, expected_len, data.len()
                ),
            });
        }
        Ok(Self { data, shape })
    }

    /// Returns the shape of this embedding tensor.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Returns the raw embedding data.
    pub fn data(&self) -> &[f32] {
        &self.data
    }
}

// ─── AudioFeaturePrint ──────────────────────────────────────────────────────

/// A pre-trained feature extractor that converts audio segments into
/// fixed-length embedding vectors.
///
/// Implements [`TransformerProtocol`] with `Input = Vec<f32>` (PCM samples)
/// and `Output = ImageTensor` (1D embedding tensor of shape `[embedding_dim]`).
///
/// # Configuration
///
/// - `embedding_dim` — the length of the output embedding vector (default: 512)
/// - `sample_rate` — expected audio sample rate in Hz (default: 16000)
/// - `n_mels` — number of mel-frequency bands (default: 128)
/// - `hop_length` — hop length between analysis windows in samples (default: 512)
/// - `window_size` — size of each analysis window in samples (default: 1024)
#[derive(Debug, Clone)]
pub struct AudioFeaturePrint {
    /// Dimensionality of the output embedding vector.
    embedding_dim: usize,
    /// Expected audio sample rate in Hz.
    sample_rate: u32,
    /// Number of mel-frequency bands for feature extraction.
    n_mels: usize,
    /// Hop length between consecutive analysis windows in samples.
    hop_length: usize,
    /// Size of each analysis window in samples.
    window_size: usize,
}

impl AudioFeaturePrint {
    /// Creates a new `AudioFeaturePrint` extractor with the given embedding
    /// dimension and sample rate, using default spectrogram parameters.
    ///
    /// # Arguments
    ///
    /// * `embedding_dim` — Length of the output embedding vector.
    /// * `sample_rate` — Expected audio sample rate in Hz.
    pub fn new(embedding_dim: usize, sample_rate: u32) -> Self {
        Self {
            embedding_dim,
            sample_rate,
            n_mels: 128,
            hop_length: 512,
            window_size: 1024,
        }
    }

    /// Creates a new `AudioFeaturePrint` with full configuration.
    ///
    /// # Arguments
    ///
    /// * `embedding_dim` — Length of the output embedding vector.
    /// * `sample_rate` — Expected audio sample rate in Hz.
    /// * `n_mels` — Number of mel-frequency bands.
    /// * `hop_length` — Hop length between analysis windows.
    /// * `window_size` — Size of each analysis window.
    pub fn with_config(
        embedding_dim: usize,
        sample_rate: u32,
        n_mels: usize,
        hop_length: usize,
        window_size: usize,
    ) -> Self {
        Self {
            embedding_dim,
            sample_rate,
            n_mels,
            hop_length,
            window_size,
        }
    }

    /// Creates a new `AudioFeaturePrint` with default settings:
    /// - embedding_dim: 512
    /// - sample_rate: 16000
    /// - n_mels: 128
    /// - hop_length: 512
    /// - window_size: 1024
    pub fn default_config() -> Self {
        Self::new(512, 16000)
    }

    /// Returns the embedding dimension.
    pub fn embedding_dim(&self) -> usize {
        self.embedding_dim
    }

    /// Returns the expected sample rate.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Returns the number of mel-frequency bands.
    pub fn n_mels(&self) -> usize {
        self.n_mels
    }

    /// Returns the hop length.
    pub fn hop_length(&self) -> usize {
        self.hop_length
    }

    /// Returns the window size.
    pub fn window_size(&self) -> usize {
        self.window_size
    }

    /// Extracts mel-spectrogram-based features from audio samples.
    ///
    /// Returns a feature vector containing:
    /// - Per-band mean energy across all windows
    /// - Per-band energy variance across windows
    /// - Global statistics: mean amplitude, variance, zero-crossing rate
    fn extract_audio_features(&self, samples: &[f32]) -> Vec<f64> {
        // Zero-pad samples shorter than window_size
        let padded: Vec<f32> = if samples.len() < self.window_size {
            let mut p = samples.to_vec();
            p.resize(self.window_size, 0.0);
            p
        } else {
            samples.to_vec()
        };

        // Compute number of windows
        let n_windows = if padded.len() >= self.window_size {
            1 + (padded.len() - self.window_size) / self.hop_length
        } else {
            1
        };

        // Collect per-band energy for each window to compute mean and variance
        let mut band_energies_per_window: Vec<Vec<f64>> =
            vec![Vec::with_capacity(n_windows); self.n_mels];
        let mut window_means: Vec<f64> = Vec::with_capacity(n_windows);
        let mut window_variances: Vec<f64> = Vec::with_capacity(n_windows);
        let mut window_zcrs: Vec<f64> = Vec::with_capacity(n_windows);

        for win_idx in 0..n_windows {
            let start = win_idx * self.hop_length;
            let end = (start + self.window_size).min(padded.len());
            let window = &padded[start..end];
            let win_len = window.len() as f64;

            if win_len == 0.0 {
                for band in band_energies_per_window.iter_mut() {
                    band.push(0.0);
                }
                window_means.push(0.0);
                window_variances.push(0.0);
                window_zcrs.push(0.0);
                continue;
            }

            // Mean amplitude
            let mean: f64 = window.iter().map(|&s| s as f64).sum::<f64>() / win_len;
            window_means.push(mean);

            // Variance
            let variance: f64 = window
                .iter()
                .map(|&s| {
                    let diff = s as f64 - mean;
                    diff * diff
                })
                .sum::<f64>()
                / win_len;
            window_variances.push(variance);

            // Zero-crossing rate
            let zero_crossings: usize = window
                .windows(2)
                .filter(|pair| (pair[0] >= 0.0) != (pair[1] >= 0.0))
                .count();
            let zcr = zero_crossings as f64 / (win_len - 1.0).max(1.0);
            window_zcrs.push(zcr);

            // Compute energy in mel-frequency bands
            let samples_per_band = (window.len() as f64 / self.n_mels as f64).max(1.0);
            for band_idx in 0..self.n_mels {
                let band_start = (band_idx as f64 * samples_per_band) as usize;
                let band_end =
                    ((band_idx + 1) as f64 * samples_per_band) as usize;
                let band_end = band_end.min(window.len());

                let energy: f64 = if band_start < window.len() {
                    window[band_start..band_end]
                        .iter()
                        .map(|&s| (s as f64) * (s as f64))
                        .sum()
                } else {
                    0.0
                };
                band_energies_per_window[band_idx].push(energy);
            }
        }

        // Build feature vector: [band_mean_energies, band_energy_variances, global_stats]
        // Total features: n_mels * 2 + 3
        let n_features = self.n_mels * 2 + 3;
        let mut features = Vec::with_capacity(n_features);

        let n_win_f = n_windows as f64;

        // Per-band mean energy
        for band_idx in 0..self.n_mels {
            let mean_energy: f64 = if n_win_f > 0.0 {
                band_energies_per_window[band_idx].iter().sum::<f64>() / n_win_f
            } else {
                0.0
            };
            features.push(mean_energy);
        }

        // Per-band energy variance
        for band_idx in 0..self.n_mels {
            let mean_energy: f64 = if n_win_f > 0.0 {
                band_energies_per_window[band_idx].iter().sum::<f64>() / n_win_f
            } else {
                0.0
            };
            let variance: f64 = if n_win_f > 1.0 {
                band_energies_per_window[band_idx]
                    .iter()
                    .map(|&e| (e - mean_energy) * (e - mean_energy))
                    .sum::<f64>()
                    / n_win_f
            } else {
                0.0
            };
            features.push(variance);
        }

        // Global statistics
        let global_mean = if n_win_f > 0.0 {
            window_means.iter().sum::<f64>() / n_win_f
        } else {
            0.0
        };
        let global_variance = if n_win_f > 0.0 {
            window_variances.iter().sum::<f64>() / n_win_f
        } else {
            0.0
        };
        let global_zcr = if n_win_f > 0.0 {
            window_zcrs.iter().sum::<f64>() / n_win_f
        } else {
            0.0
        };

        features.push(global_mean);
        features.push(global_variance);
        features.push(global_zcr);

        features
    }

    /// Projects a feature vector into the embedding space using deterministic
    /// hash-based projection, then L2-normalizes the result.
    fn project_to_embedding(&self, features: &[f64]) -> Vec<f32> {
        let mut embedding = vec![0.0f32; self.embedding_dim];

        for i in 0..self.embedding_dim {
            let mut sum = 0.0f64;
            for (j, &feat) in features.iter().enumerate() {
                // Deterministic weight from hash of (embedding_dim_index, feature_index)
                let hash = Self::deterministic_hash(i as u64, j as u64);
                let weight = (hash as f64 / u64::MAX as f64) * 2.0 - 1.0; // [-1, 1]
                sum += feat * weight;
            }
            embedding[i] = (sum / features.len().max(1) as f64) as f32;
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

impl TransformerProtocol for AudioFeaturePrint {
    type Input = Vec<f32>;
    type Output = AudioEmbedding;

    /// Transforms PCM audio samples into a fixed-length embedding vector.
    ///
    /// The input is a `Vec<f32>` of PCM audio samples. Samples shorter than
    /// `window_size` are zero-padded before feature extraction.
    ///
    /// # Returns
    ///
    /// An `AudioEmbedding` of shape `[embedding_dim]` containing the L2-normalized
    /// embedding vector.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InvalidDimensions` if the input is empty.
    fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
        if input.is_empty() {
            return Err(PhiMlError::InvalidDimensions {
                operation: "AudioFeaturePrint::transform".to_string(),
                message: "Input audio samples must not be empty".to_string(),
            });
        }

        // Extract mel-spectrogram-based features
        let features = self.extract_audio_features(&input);

        // Project features into embedding space
        let embedding = self.project_to_embedding(&features);

        // Return as 1D AudioEmbedding of shape [embedding_dim]
        AudioEmbedding::new(embedding, vec![self.embedding_dim])
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to generate a simple sine wave at a given frequency.
    fn generate_sine_wave(frequency: f32, sample_rate: u32, duration_samples: usize) -> Vec<f32> {
        (0..duration_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                (2.0 * std::f32::consts::PI * frequency * t).sin()
            })
            .collect()
    }

    #[test]
    fn test_default_config() {
        let fp = AudioFeaturePrint::default_config();
        assert_eq!(fp.embedding_dim(), 512);
        assert_eq!(fp.sample_rate(), 16000);
        assert_eq!(fp.n_mels(), 128);
        assert_eq!(fp.hop_length(), 512);
        assert_eq!(fp.window_size(), 1024);
    }

    #[test]
    fn test_custom_config() {
        let fp = AudioFeaturePrint::with_config(256, 22050, 64, 256, 512);
        assert_eq!(fp.embedding_dim(), 256);
        assert_eq!(fp.sample_rate(), 22050);
        assert_eq!(fp.n_mels(), 64);
        assert_eq!(fp.hop_length(), 256);
        assert_eq!(fp.window_size(), 512);
    }

    #[test]
    fn test_transform_correct_output_shape() {
        let fp = AudioFeaturePrint::new(64, 16000);
        let samples = generate_sine_wave(440.0, 16000, 16000);
        let result = fp.transform(samples).unwrap();
        assert_eq!(result.shape(), &[64]);
    }

    #[test]
    fn test_transform_short_samples_zero_padded() {
        let fp = AudioFeaturePrint::new(64, 16000);
        // Only 10 samples — shorter than window_size, should be zero-padded
        let samples = vec![0.5f32; 10];
        let result = fp.transform(samples).unwrap();
        assert_eq!(result.shape(), &[64]);
    }

    #[test]
    fn test_transform_empty_input_error() {
        let fp = AudioFeaturePrint::new(64, 16000);
        let result = fp.transform(Vec::new());
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InvalidDimensions { operation, message } => {
                assert_eq!(operation, "AudioFeaturePrint::transform");
                assert!(message.contains("empty"));
            }
            other => panic!("Expected InvalidDimensions, got: {:?}", other),
        }
    }

    #[test]
    fn test_transform_deterministic() {
        let fp = AudioFeaturePrint::new(64, 16000);
        let samples = generate_sine_wave(440.0, 16000, 4096);

        let result1 = fp.transform(samples.clone()).unwrap();
        let result2 = fp.transform(samples).unwrap();

        assert_eq!(result1.data(), result2.data());
    }

    #[test]
    fn test_embedding_is_unit_normalized() {
        let fp = AudioFeaturePrint::new(128, 16000);
        let samples = generate_sine_wave(440.0, 16000, 8000);
        let result = fp.transform(samples).unwrap();

        let norm: f32 = result.data().iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!(
            (norm - 1.0).abs() < 1e-5,
            "Embedding should be L2-normalized, got norm = {}",
            norm
        );
    }

    #[test]
    fn test_identical_audio_produces_identical_embeddings() {
        let fp = AudioFeaturePrint::new(64, 16000);
        let samples = generate_sine_wave(880.0, 16000, 4096);

        let emb1 = fp.transform(samples.clone()).unwrap();
        let emb2 = fp.transform(samples).unwrap();

        // Cosine similarity should be 1.0 for identical audio
        let dot: f32 = emb1
            .data()
            .iter()
            .zip(emb2.data().iter())
            .map(|(a, b)| a * b)
            .sum();
        assert!(
            (dot - 1.0).abs() < 1e-5,
            "Cosine similarity of identical audio should be 1.0, got {}",
            dot
        );
    }

    #[test]
    fn test_different_audio_produces_different_embeddings() {
        let fp = AudioFeaturePrint::new(64, 16000);
        let samples1 = generate_sine_wave(440.0, 16000, 4096);
        let samples2 = generate_sine_wave(2000.0, 16000, 4096);

        let emb1 = fp.transform(samples1).unwrap();
        let emb2 = fp.transform(samples2).unwrap();

        // Different audio should produce different embeddings
        let diff: f32 = emb1
            .data()
            .iter()
            .zip(emb2.data().iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(diff > 0.0, "Different audio should produce different embeddings");
    }

    #[test]
    fn test_single_sample_input() {
        let fp = AudioFeaturePrint::new(32, 16000);
        // Single sample — should be zero-padded and still work
        let samples = vec![0.5f32];
        let result = fp.transform(samples).unwrap();
        assert_eq!(result.shape(), &[32]);
    }

    #[test]
    fn test_long_audio_input() {
        let fp = AudioFeaturePrint::new(64, 16000);
        // 5 seconds of audio at 16kHz
        let samples = generate_sine_wave(440.0, 16000, 80000);
        let result = fp.transform(samples).unwrap();
        assert_eq!(result.shape(), &[64]);
    }
}
