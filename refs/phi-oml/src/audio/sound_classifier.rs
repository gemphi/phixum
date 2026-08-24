//! Sound classification task model.
//!
//! Provides `MLSoundClassifier` — a turnkey audio segment classifier that extracts
//! mel-spectrogram-like features from raw PCM audio samples and trains a classification
//! head to categorize sounds into labeled categories.
//!
//! # Feature Extraction
//!
//! Instead of a full FFT-based mel-spectrogram, this implementation uses a simplified
//! windowed energy feature approach: for each analysis window, it computes mean amplitude,
//! variance, zero-crossing rate, and energy in configurable frequency bands. This keeps
//! the implementation self-contained without external DSP dependencies.

use crate::error::PhiMlError;

// ─── Configuration ──────────────────────────────────────────────────────────

/// Configuration for the sound classifier's feature extraction and training.
#[derive(Debug, Clone)]
pub struct SoundClassifierConfig {
    /// Audio sample rate in Hz (default: 16000).
    pub sample_rate: u32,
    /// Number of mel-frequency bands for feature extraction (default: 128).
    pub n_mels: usize,
    /// Hop length between consecutive analysis windows in samples (default: 512).
    pub hop_length: usize,
    /// Size of each analysis window in samples (default: 1024).
    pub window_size: usize,
}

impl Default for SoundClassifierConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16000,
            n_mels: 128,
            hop_length: 512,
            window_size: 1024,
        }
    }
}

// ─── MLSoundClassifier ──────────────────────────────────────────────────────

/// Audio segment classifier using mel-spectrogram-like feature extraction.
///
/// Classifies audio segments into labeled categories by extracting windowed
/// energy features and training a simple classification head (logistic regression).
///
/// # Example
///
/// ```ignore
/// use phi_oml::audio::{MLSoundClassifier, SoundClassifierConfig};
///
/// let data = vec![
///     (vec![0.1, 0.2, 0.3, /* ... */], "speech".to_string()),
///     (vec![0.5, -0.3, 0.1, /* ... */], "music".to_string()),
/// ];
/// let config = SoundClassifierConfig::default();
/// let classifier = MLSoundClassifier::train(&data, config).unwrap();
/// let predictions = classifier.predict(&[0.1, 0.2, 0.3]).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct MLSoundClassifier {
    /// Per-class weight vectors for the classification head.
    /// weights[class_idx] = feature weights for that class.
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Ordered list of class labels.
    labels: Vec<String>,
    /// Configuration used during training.
    config: SoundClassifierConfig,
    /// Number of features extracted per sample.
    n_features: usize,
}

impl MLSoundClassifier {
    /// Trains a sound classifier on labeled audio data.
    ///
    /// # Arguments
    ///
    /// * `data` — Slice of (audio_samples, label) pairs where audio_samples is
    ///   a `Vec<f32>` of PCM samples at the configured sample rate.
    /// * `config` — Feature extraction and training configuration.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InsufficientData` if fewer than 2 distinct labels are present.
    pub fn train(
        data: &[(Vec<f32>, String)],
        config: SoundClassifierConfig,
    ) -> Result<Self, PhiMlError> {
        // Collect distinct labels
        let mut labels: Vec<String> = Vec::new();
        for (_, label) in data {
            if !labels.contains(label) {
                labels.push(label.clone());
            }
        }
        labels.sort();

        if labels.len() < 2 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLSoundClassifier::train".to_string(),
                message: format!(
                    "Training data must contain at least 2 distinct labels (found {})",
                    labels.len()
                ),
            });
        }

        // Extract features for all samples
        let features: Vec<Vec<f64>> = data
            .iter()
            .map(|(samples, _)| extract_mel_features(samples, &config))
            .collect();

        let n_features = if features.is_empty() {
            compute_feature_count(&config)
        } else {
            features[0].len()
        };

        // Map labels to class indices
        let targets: Vec<usize> = data
            .iter()
            .map(|(_, label)| labels.iter().position(|l| l == label).unwrap())
            .collect();

        let n_classes = labels.len();
        let n_samples = features.len();

        // Train one-vs-rest logistic regression classification head
        let learning_rate = 0.01;
        let n_iterations = 100;

        let mut weights = vec![vec![0.0f64; n_features]; n_classes];
        let mut biases = vec![0.0f64; n_classes];

        for class_idx in 0..n_classes {
            // Binary targets: 1.0 if class matches, else 0.0
            let binary_targets: Vec<f64> = targets
                .iter()
                .map(|&t| if t == class_idx { 1.0 } else { 0.0 })
                .collect();

            for _ in 0..n_iterations {
                let mut grad_w = vec![0.0f64; n_features];
                let mut grad_b = 0.0f64;

                for i in 0..n_samples {
                    let z: f64 = features[i]
                        .iter()
                        .zip(weights[class_idx].iter())
                        .map(|(x, w)| x * w)
                        .sum::<f64>()
                        + biases[class_idx];
                    let pred = sigmoid(z);
                    let error = pred - binary_targets[i];

                    for j in 0..n_features {
                        grad_w[j] += error * features[i][j];
                    }
                    grad_b += error;
                }

                // Update weights with gradient descent
                let scale = learning_rate / n_samples as f64;
                for j in 0..n_features {
                    weights[class_idx][j] -= scale * grad_w[j];
                }
                biases[class_idx] -= scale * grad_b;
            }
        }

        Ok(Self {
            weights,
            biases,
            labels,
            config,
            n_features,
        })
    }

    /// Predicts class labels for the given audio samples.
    ///
    /// Returns a ranked list of (label, confidence) pairs sorted by descending confidence.
    /// Confidence values are normalized probabilities summing to 1.0.
    ///
    /// # Arguments
    ///
    /// * `audio_samples` — Raw PCM audio samples at the configured sample rate.
    pub fn predict(&self, audio_samples: &[f32]) -> Result<Vec<(String, f32)>, PhiMlError> {
        let features = extract_mel_features(audio_samples, &self.config);

        // Compute raw scores for each class
        let mut scores: Vec<f64> = Vec::with_capacity(self.labels.len());
        for class_idx in 0..self.labels.len() {
            let z: f64 = features
                .iter()
                .zip(self.weights[class_idx].iter())
                .map(|(x, w)| x * w)
                .sum::<f64>()
                + self.biases[class_idx];
            scores.push(z);
        }

        // Softmax normalization for confidence values
        let max_score = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exp_scores: Vec<f64> = scores.iter().map(|&s| (s - max_score).exp()).collect();
        let sum_exp: f64 = exp_scores.iter().sum();

        let mut predictions: Vec<(String, f32)> = self
            .labels
            .iter()
            .zip(exp_scores.iter())
            .map(|(label, &exp_s)| {
                let confidence = (exp_s / sum_exp) as f32;
                (label.clone(), confidence)
            })
            .collect();

        // Sort by descending confidence
        predictions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Ok(predictions)
    }

    /// Returns the class labels learned during training.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Returns the configuration used during training.
    pub fn config(&self) -> &SoundClassifierConfig {
        &self.config
    }

    /// Returns the number of features extracted per audio sample.
    pub fn feature_count(&self) -> usize {
        self.n_features
    }
}

// ─── Feature Extraction ─────────────────────────────────────────────────────

/// Computes the number of features that will be extracted for a given config.
fn compute_feature_count(config: &SoundClassifierConfig) -> usize {
    // Features per window: n_mels band energies + mean + variance + zero_crossing_rate
    // We produce one feature vector summarizing all windows (aggregated statistics).
    // Per-band: mean energy across windows
    // Plus global: overall mean, variance, zero-crossing rate
    config.n_mels + 3
}

/// Extracts mel-spectrogram-like features from audio samples.
///
/// This simplified implementation:
/// 1. Zero-pads samples shorter than window_size
/// 2. Splits audio into overlapping windows (window_size with hop_length stride)
/// 3. For each window, computes energy in n_mels frequency bands
/// 4. Aggregates across windows to produce a fixed-length feature vector
fn extract_mel_features(samples: &[f32], config: &SoundClassifierConfig) -> Vec<f64> {
    // Zero-pad samples shorter than window_size
    let padded: Vec<f32> = if samples.len() < config.window_size {
        let mut p = samples.to_vec();
        p.resize(config.window_size, 0.0);
        p
    } else {
        samples.to_vec()
    };

    let n_features = compute_feature_count(config);
    let mut feature_vector = vec![0.0f64; n_features];

    // Compute number of windows
    let n_windows = if padded.len() >= config.window_size {
        1 + (padded.len() - config.window_size) / config.hop_length
    } else {
        1
    };

    // Accumulate per-band energy across all windows
    let mut band_energies = vec![0.0f64; config.n_mels];
    let mut total_mean = 0.0f64;
    let mut total_variance = 0.0f64;
    let mut total_zcr = 0.0f64;

    for win_idx in 0..n_windows {
        let start = win_idx * config.hop_length;
        let end = (start + config.window_size).min(padded.len());
        let window = &padded[start..end];

        // Compute window statistics
        let win_len = window.len() as f64;
        if win_len == 0.0 {
            continue;
        }

        // Mean amplitude
        let mean: f64 = window.iter().map(|&s| s as f64).sum::<f64>() / win_len;

        // Variance
        let variance: f64 = window
            .iter()
            .map(|&s| {
                let diff = s as f64 - mean;
                diff * diff
            })
            .sum::<f64>()
            / win_len;

        // Zero-crossing rate
        let zero_crossings: usize = window
            .windows(2)
            .filter(|pair| (pair[0] >= 0.0) != (pair[1] >= 0.0))
            .count();
        let zcr = zero_crossings as f64 / (win_len - 1.0).max(1.0);

        total_mean += mean;
        total_variance += variance;
        total_zcr += zcr;

        // Compute energy in mel-frequency bands
        // Simplified: divide the window into n_mels equal sub-bands and compute
        // the energy (sum of squared amplitudes) in each sub-band
        let samples_per_band = (window.len() as f64 / config.n_mels as f64).max(1.0);
        for band_idx in 0..config.n_mels {
            let band_start = (band_idx as f64 * samples_per_band) as usize;
            let band_end = ((band_idx + 1) as f64 * samples_per_band) as usize;
            let band_end = band_end.min(window.len());

            if band_start < window.len() {
                let energy: f64 = window[band_start..band_end]
                    .iter()
                    .map(|&s| (s as f64) * (s as f64))
                    .sum();
                band_energies[band_idx] += energy;
            }
        }
    }

    // Average across windows
    let n_windows_f = n_windows as f64;
    if n_windows_f > 0.0 {
        for band_idx in 0..config.n_mels {
            feature_vector[band_idx] = band_energies[band_idx] / n_windows_f;
        }
        feature_vector[config.n_mels] = total_mean / n_windows_f;
        feature_vector[config.n_mels + 1] = total_variance / n_windows_f;
        feature_vector[config.n_mels + 2] = total_zcr / n_windows_f;
    }

    feature_vector
}

/// Sigmoid activation function.
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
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
    fn test_train_basic() {
        let config = SoundClassifierConfig::default();
        let data = vec![
            (generate_sine_wave(440.0, 16000, 2048), "tone_a".to_string()),
            (generate_sine_wave(440.0, 16000, 2048), "tone_a".to_string()),
            (generate_sine_wave(880.0, 16000, 2048), "tone_b".to_string()),
            (generate_sine_wave(880.0, 16000, 2048), "tone_b".to_string()),
        ];

        let classifier = MLSoundClassifier::train(&data, config).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert!(classifier.labels().contains(&"tone_a".to_string()));
        assert!(classifier.labels().contains(&"tone_b".to_string()));
    }

    #[test]
    fn test_train_insufficient_labels() {
        let config = SoundClassifierConfig::default();
        let data = vec![
            (vec![0.1, 0.2, 0.3], "only_one".to_string()),
            (vec![0.4, 0.5, 0.6], "only_one".to_string()),
        ];

        let result = MLSoundClassifier::train(&data, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { operation, message } => {
                assert_eq!(operation, "MLSoundClassifier::train");
                assert!(message.contains("2 distinct labels"));
            }
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_returns_ranked_results() {
        let config = SoundClassifierConfig::default();
        let data = vec![
            (generate_sine_wave(440.0, 16000, 2048), "low".to_string()),
            (generate_sine_wave(440.0, 16000, 2048), "low".to_string()),
            (generate_sine_wave(440.0, 16000, 2048), "low".to_string()),
            (generate_sine_wave(2000.0, 16000, 2048), "high".to_string()),
            (generate_sine_wave(2000.0, 16000, 2048), "high".to_string()),
            (generate_sine_wave(2000.0, 16000, 2048), "high".to_string()),
        ];

        let classifier = MLSoundClassifier::train(&data, config).unwrap();
        let predictions = classifier.predict(&generate_sine_wave(440.0, 16000, 2048)).unwrap();

        // Should return all labels
        assert_eq!(predictions.len(), 2);

        // Should be sorted by descending confidence
        assert!(predictions[0].1 >= predictions[1].1);

        // Confidences should sum to approximately 1.0
        let total: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!((total - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_zero_padding_short_samples() {
        let config = SoundClassifierConfig {
            window_size: 1024,
            ..Default::default()
        };

        // Samples shorter than window_size should be zero-padded
        let short_samples = vec![0.1, 0.2, 0.3]; // Only 3 samples
        let data = vec![
            (short_samples.clone(), "short_a".to_string()),
            (vec![0.5; 10], "short_b".to_string()),
        ];

        let classifier = MLSoundClassifier::train(&data, config).unwrap();
        // Should not panic — zero-padding handles short samples
        let predictions = classifier.predict(&short_samples).unwrap();
        assert_eq!(predictions.len(), 2);
    }

    #[test]
    fn test_feature_extraction_zero_pad() {
        let config = SoundClassifierConfig {
            window_size: 1024,
            n_mels: 4,
            hop_length: 512,
            ..Default::default()
        };

        // Short sample gets zero-padded
        let short = vec![1.0f32; 10];
        let features = extract_mel_features(&short, &config);
        assert_eq!(features.len(), compute_feature_count(&config));
        assert_eq!(features.len(), 7); // 4 bands + mean + variance + zcr
    }

    #[test]
    fn test_feature_extraction_normal_length() {
        let config = SoundClassifierConfig {
            window_size: 512,
            n_mels: 8,
            hop_length: 256,
            ..Default::default()
        };

        let samples = generate_sine_wave(440.0, 16000, 2048);
        let features = extract_mel_features(&samples, &config);
        assert_eq!(features.len(), 11); // 8 bands + mean + variance + zcr

        // Energy should be non-negative
        for &f in &features[..8] {
            assert!(f >= 0.0, "Band energy should be non-negative");
        }
    }

    #[test]
    fn test_config_defaults() {
        let config = SoundClassifierConfig::default();
        assert_eq!(config.sample_rate, 16000);
        assert_eq!(config.n_mels, 128);
        assert_eq!(config.hop_length, 512);
        assert_eq!(config.window_size, 1024);
    }

    #[test]
    fn test_empty_training_data() {
        let config = SoundClassifierConfig::default();
        let data: Vec<(Vec<f32>, String)> = vec![];

        let result = MLSoundClassifier::train(&data, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }
}
