//! Activity classification task model.
//!
//! Provides `MLActivityClassifier` — a temporal classification model for time-series
//! sensor data (accelerometer, gyroscope). It uses sliding window feature extraction
//! to classify activities from multi-channel sensor readings.
//!
//! # Feature Extraction
//!
//! For each sensor window of shape `[window_length, num_channels]`, the classifier
//! flattens the window into a feature vector and applies statistical aggregation
//! (mean, variance, min, max per channel) to produce a fixed-length representation.

use crate::error::PhiMlError;

// ─── Configuration ──────────────────────────────────────────────────────────

/// Configuration for the activity classifier.
#[derive(Debug, Clone)]
pub struct ActivityClassifierConfig {
    /// Number of time steps in each sensor window.
    pub window_size: usize,
    /// Number of time steps for each prediction window (stride).
    pub prediction_window: usize,
    /// Number of sensor channels (e.g., 6 for accel_xyz + gyro_xyz).
    pub num_channels: usize,
}

impl Default for ActivityClassifierConfig {
    fn default() -> Self {
        Self {
            window_size: 50,
            prediction_window: 25,
            num_channels: 6,
        }
    }
}

// ─── MLActivityClassifier ───────────────────────────────────────────────────

/// Time-series sensor data classifier using sliding window feature extraction.
///
/// Classifies activities from multi-channel sensor readings (accelerometer/gyroscope)
/// by extracting statistical features per channel and training a logistic regression
/// classification head.
///
/// # Example
///
/// ```ignore
/// use phi_oml::audio::{MLActivityClassifier, ActivityClassifierConfig};
///
/// let config = ActivityClassifierConfig {
///     window_size: 50,
///     prediction_window: 25,
///     num_channels: 6,
/// };
/// // Each sample: (sensor_window [window_length x num_channels], label)
/// let data = vec![
///     (vec![vec![0.1; 6]; 50], "walking".to_string()),
///     (vec![vec![0.5; 6]; 50], "running".to_string()),
/// ];
/// let classifier = MLActivityClassifier::train(&data, config).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct MLActivityClassifier {
    /// Per-class weight vectors for the classification head.
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Ordered list of class labels.
    labels: Vec<String>,
    /// Configuration used during training.
    config: ActivityClassifierConfig,
}

impl MLActivityClassifier {
    /// Trains an activity classifier on labeled sensor data.
    ///
    /// # Arguments
    ///
    /// * `data` — Slice of (sensor_window, label) pairs where sensor_window is
    ///   a `Vec<Vec<f64>>` of shape `[window_length, num_channels]`.
    /// * `config` — Classifier configuration specifying window and channel parameters.
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if fewer than 2 distinct labels.
    /// - Returns `PhiMlError::ShapeMismatch` if any sensor window's channel count
    ///   does not match `config.num_channels`.
    pub fn train(
        data: &[(Vec<Vec<f64>>, String)],
        config: ActivityClassifierConfig,
    ) -> Result<Self, PhiMlError> {
        // Validate channel counts
        for (i, (window, _)) in data.iter().enumerate() {
            for (t, frame) in window.iter().enumerate() {
                if frame.len() != config.num_channels {
                    return Err(PhiMlError::ShapeMismatch {
                        operation: "MLActivityClassifier::train".to_string(),
                        message: format!(
                            "Sample {} frame {} has {} channels, expected {}",
                            i, t, frame.len(), config.num_channels
                        ),
                    });
                }
            }
        }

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
                operation: "MLActivityClassifier::train".to_string(),
                message: format!(
                    "Training data must contain at least 2 distinct labels (found {})",
                    labels.len()
                ),
            });
        }

        // Extract features for all samples
        let features: Vec<Vec<f64>> = data
            .iter()
            .map(|(window, _)| extract_activity_features(window, &config))
            .collect();

        let n_features = compute_activity_feature_count(&config);

        // Map labels to class indices
        let targets: Vec<usize> = data
            .iter()
            .map(|(_, label)| labels.iter().position(|l| l == label).unwrap())
            .collect();

        let n_classes = labels.len();
        let n_samples = features.len();

        // Train one-vs-rest logistic regression
        let learning_rate = 0.01;
        let n_iterations = 100;

        let mut weights = vec![vec![0.0f64; n_features]; n_classes];
        let mut biases = vec![0.0f64; n_classes];

        for class_idx in 0..n_classes {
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
        })
    }

    /// Predicts activity labels for the given sensor window.
    ///
    /// Returns a ranked list of (label, confidence) pairs sorted by descending confidence.
    ///
    /// # Arguments
    ///
    /// * `sensor_window` — A slice of frames, each frame being a `Vec<f64>` of length
    ///   `num_channels`.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::ShapeMismatch` if any frame's channel count does not match
    /// the configured `num_channels`.
    pub fn predict(
        &self,
        sensor_window: &[Vec<f64>],
    ) -> Result<Vec<(String, f32)>, PhiMlError> {
        // Validate channel counts
        for (t, frame) in sensor_window.iter().enumerate() {
            if frame.len() != self.config.num_channels {
                return Err(PhiMlError::ShapeMismatch {
                    operation: "MLActivityClassifier::predict".to_string(),
                    message: format!(
                        "Frame {} has {} channels, expected {}",
                        t, frame.len(), self.config.num_channels
                    ),
                });
            }
        }

        let features = extract_activity_features(sensor_window, &self.config);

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

        // Softmax normalization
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

        predictions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Ok(predictions)
    }

    /// Returns the class labels learned during training.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Returns the configuration used during training.
    pub fn config(&self) -> &ActivityClassifierConfig {
        &self.config
    }
}

// ─── Feature Extraction ─────────────────────────────────────────────────────

/// Computes the number of features extracted per sensor window.
///
/// Per channel: mean, variance, min, max = 4 features.
/// Total = num_channels * 4.
fn compute_activity_feature_count(config: &ActivityClassifierConfig) -> usize {
    config.num_channels * 4
}

/// Extracts statistical features from a sensor window.
///
/// For each channel, computes: mean, variance, min, max.
/// The sensor window is `[window_length, num_channels]`.
fn extract_activity_features(window: &[Vec<f64>], config: &ActivityClassifierConfig) -> Vec<f64> {
    let n_features = compute_activity_feature_count(config);
    let mut features = vec![0.0f64; n_features];

    if window.is_empty() {
        return features;
    }

    let n_frames = window.len() as f64;

    for ch in 0..config.num_channels {
        // Collect all values for this channel
        let values: Vec<f64> = window.iter().map(|frame| {
            if ch < frame.len() { frame[ch] } else { 0.0 }
        }).collect();

        let mean = values.iter().sum::<f64>() / n_frames;
        let variance = values.iter().map(|&v| (v - mean) * (v - mean)).sum::<f64>() / n_frames;
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        let base = ch * 4;
        features[base] = mean;
        features[base + 1] = variance;
        features[base + 2] = min;
        features[base + 3] = max;
    }

    features
}

/// Sigmoid activation function.
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sensor_window(value: f64, window_size: usize, num_channels: usize) -> Vec<Vec<f64>> {
        vec![vec![value; num_channels]; window_size]
    }

    #[test]
    fn test_train_basic() {
        let config = ActivityClassifierConfig {
            window_size: 10,
            prediction_window: 5,
            num_channels: 6,
        };

        let data = vec![
            (make_sensor_window(0.1, 10, 6), "walking".to_string()),
            (make_sensor_window(0.1, 10, 6), "walking".to_string()),
            (make_sensor_window(0.9, 10, 6), "running".to_string()),
            (make_sensor_window(0.9, 10, 6), "running".to_string()),
        ];

        let classifier = MLActivityClassifier::train(&data, config).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert!(classifier.labels().contains(&"walking".to_string()));
        assert!(classifier.labels().contains(&"running".to_string()));
    }

    #[test]
    fn test_train_channel_mismatch() {
        let config = ActivityClassifierConfig {
            window_size: 10,
            prediction_window: 5,
            num_channels: 6,
        };

        // Window with wrong channel count (3 instead of 6)
        let data = vec![
            (make_sensor_window(0.1, 10, 3), "walking".to_string()),
            (make_sensor_window(0.9, 10, 6), "running".to_string()),
        ];

        let result = MLActivityClassifier::train(&data, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLActivityClassifier::train");
                assert!(message.contains("3 channels"));
                assert!(message.contains("expected 6"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_train_insufficient_labels() {
        let config = ActivityClassifierConfig::default();
        let data = vec![
            (make_sensor_window(0.1, 50, 6), "only_one".to_string()),
        ];

        let result = MLActivityClassifier::train(&data, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_returns_ranked_results() {
        let config = ActivityClassifierConfig {
            window_size: 10,
            prediction_window: 5,
            num_channels: 3,
        };

        let data = vec![
            (make_sensor_window(0.1, 10, 3), "idle".to_string()),
            (make_sensor_window(0.1, 10, 3), "idle".to_string()),
            (make_sensor_window(0.1, 10, 3), "idle".to_string()),
            (make_sensor_window(0.9, 10, 3), "active".to_string()),
            (make_sensor_window(0.9, 10, 3), "active".to_string()),
            (make_sensor_window(0.9, 10, 3), "active".to_string()),
        ];

        let classifier = MLActivityClassifier::train(&data, config).unwrap();
        let predictions = classifier.predict(&make_sensor_window(0.1, 10, 3)).unwrap();

        assert_eq!(predictions.len(), 2);
        // Sorted by descending confidence
        assert!(predictions[0].1 >= predictions[1].1);
        // Confidences sum to ~1.0
        let total: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!((total - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_predict_channel_mismatch() {
        let config = ActivityClassifierConfig {
            window_size: 10,
            prediction_window: 5,
            num_channels: 6,
        };

        let data = vec![
            (make_sensor_window(0.1, 10, 6), "a".to_string()),
            (make_sensor_window(0.9, 10, 6), "b".to_string()),
        ];

        let classifier = MLActivityClassifier::train(&data, config).unwrap();

        // Predict with wrong channel count
        let result = classifier.predict(&make_sensor_window(0.5, 10, 3));
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLActivityClassifier::predict");
                assert!(message.contains("3 channels"));
                assert!(message.contains("expected 6"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_empty_window() {
        let config = ActivityClassifierConfig {
            window_size: 10,
            prediction_window: 5,
            num_channels: 3,
        };

        let data = vec![
            (make_sensor_window(0.1, 10, 3), "a".to_string()),
            (make_sensor_window(0.9, 10, 3), "b".to_string()),
        ];

        let classifier = MLActivityClassifier::train(&data, config).unwrap();

        // Empty window should still produce predictions (features will be zeros)
        let empty_window: Vec<Vec<f64>> = vec![];
        let predictions = classifier.predict(&empty_window).unwrap();
        assert_eq!(predictions.len(), 2);
    }
}
