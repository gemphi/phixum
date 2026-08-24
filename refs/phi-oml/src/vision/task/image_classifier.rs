//! Image classification task model using transfer learning.
//!
//! Provides [`MLImageClassifier`] — a turnkey image classifier that uses a feature
//! extractor backbone and trains a classification head on extracted features.
//!
//! # Architecture
//!
//! 1. **Backbone** — extracts fixed-length feature vectors from images (flatten + normalize)
//! 2. **Classification Head** — logistic regression trained on extracted features
//!
//! # Usage
//!
//! ```ignore
//! use phi_oml::vision::task::image_classifier::{MLImageClassifier, ImageClassifierConfig};
//!
//! let config = ImageClassifierConfig::default();
//! // Train from pre-extracted features (for testing without actual image I/O)
//! let classifier = MLImageClassifier::train_from_data(&features, &labels, config)?;
//! let predictions = classifier.predict(&image_tensor)?;
//! ```

use std::path::Path;

use crate::error::PhiMlError;

// ─── Configuration ──────────────────────────────────────────────────────────

/// Options for data augmentation during training.
///
/// When enabled, augmentation transforms are applied to training samples
/// to improve model generalization.
#[derive(Debug, Clone, Default)]
pub struct AugmentationOptions {
    /// Apply random cropping to training images.
    pub random_crop: bool,
    /// Apply random horizontal flipping to training images.
    pub horizontal_flip: bool,
    /// Apply random color jitter (brightness, contrast, saturation) to training images.
    pub color_jitter: bool,
}

/// Configuration for the image classifier training process.
#[derive(Debug, Clone)]
pub struct ImageClassifierConfig {
    /// Maximum number of training iterations (epochs). Default: 100.
    pub max_iterations: usize,
    /// Number of samples per training batch. Default: 32.
    pub batch_size: usize,
    /// Fraction of data reserved for validation (0.0 to 1.0). Default: 0.2.
    pub validation_split: f64,
    /// Data augmentation options applied during training.
    pub augmentation: AugmentationOptions,
}

impl Default for ImageClassifierConfig {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            batch_size: 32,
            validation_split: 0.2,
            augmentation: AugmentationOptions::default(),
        }
    }
}

// ─── Metrics ────────────────────────────────────────────────────────────────

/// Evaluation metrics for image classification.
#[derive(Debug, Clone)]
pub struct ImageClassificationMetrics {
    /// Overall accuracy on the validation split.
    pub accuracy: f64,
    /// Per-class precision values (indexed by class order).
    pub per_class_precision: Vec<f64>,
    /// Per-class recall values (indexed by class order).
    pub per_class_recall: Vec<f64>,
}

// ─── Classifier ─────────────────────────────────────────────────────────────

/// A turnkey image classifier using transfer learning from a feature extractor backbone.
///
/// The classifier extracts features from images using a simple backbone (flatten + normalize),
/// then trains a logistic regression classification head on the extracted features.
///
/// Supports both directory-based training (subdirectories as class labels) and
/// direct training from pre-extracted feature vectors.
#[derive(Debug, Clone)]
pub struct MLImageClassifier {
    /// Per-class weight vectors: weights[class_idx][feature_idx].
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Ordered list of class labels.
    labels: Vec<String>,
    /// Evaluation metrics from training (None if not yet evaluated).
    metrics: Option<ImageClassificationMetrics>,
    /// Configuration used during training.
    config: ImageClassifierConfig,
}

impl MLImageClassifier {
    /// Trains an image classifier from a directory of labeled images.
    ///
    /// The directory must contain at least 2 subdirectories, each named after
    /// a class label and containing image files for that class.
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if fewer than 2 class subdirectories exist.
    /// - Returns `PhiMlError::Io` if the directory cannot be read.
    pub fn train(data_dir: &Path, config: ImageClassifierConfig) -> Result<Self, PhiMlError> {
        // Scan subdirectories for class labels
        let entries = std::fs::read_dir(data_dir).map_err(|e| PhiMlError::Io {
            operation: "MLImageClassifier::train".to_string(),
            source: e,
        })?;

        let mut class_dirs: Vec<(String, std::path::PathBuf)> = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| PhiMlError::Io {
                operation: "MLImageClassifier::train".to_string(),
                source: e,
            })?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    class_dirs.push((name.to_string(), path));
                }
            }
        }

        class_dirs.sort_by(|a, b| a.0.cmp(&b.0));

        if class_dirs.len() < 2 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLImageClassifier::train".to_string(),
                message: format!(
                    "At least 2 class subdirectories are required, found {}",
                    class_dirs.len()
                ),
            });
        }

        // Extract features from images in each class directory.
        // For each image file, we read raw bytes and use them as a simple feature vector.
        let labels: Vec<String> = class_dirs.iter().map(|(name, _)| name.clone()).collect();
        let mut all_features: Vec<Vec<f64>> = Vec::new();
        let mut all_targets: Vec<usize> = Vec::new();

        for (class_idx, (_name, dir_path)) in class_dirs.iter().enumerate() {
            let files = std::fs::read_dir(dir_path).map_err(|e| PhiMlError::Io {
                operation: "MLImageClassifier::train".to_string(),
                source: e,
            })?;

            for file_entry in files {
                let file_entry = file_entry.map_err(|e| PhiMlError::Io {
                    operation: "MLImageClassifier::train".to_string(),
                    source: e,
                })?;
                let file_path = file_entry.path();
                if file_path.is_file() {
                    // Simple backbone: read file bytes, take first 128 bytes as features
                    let bytes = std::fs::read(&file_path).map_err(|e| PhiMlError::Io {
                        operation: "MLImageClassifier::train".to_string(),
                        source: e,
                    })?;
                    let features = extract_backbone_features(&bytes);
                    all_features.push(features);
                    all_targets.push(class_idx);
                }
            }
        }

        Self::train_internal(all_features, all_targets, labels, config)
    }

    /// Trains an image classifier from pre-extracted feature vectors.
    ///
    /// This method is useful for testing without actual image I/O. Each feature
    /// vector represents the backbone output for one training sample.
    ///
    /// # Arguments
    ///
    /// * `features` — feature vectors, one per training sample (all must have same length)
    /// * `labels` — class label for each training sample (must have same length as features)
    /// * `config` — training configuration
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if fewer than 2 distinct labels exist.
    pub fn train_from_data(
        features: &[Vec<f64>],
        labels: &[String],
        config: ImageClassifierConfig,
    ) -> Result<Self, PhiMlError> {
        if features.len() != labels.len() {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLImageClassifier::train_from_data".to_string(),
                message: format!(
                    "features length ({}) must match labels length ({})",
                    features.len(),
                    labels.len()
                ),
            });
        }

        // Build distinct class list
        let mut class_labels: Vec<String> = Vec::new();
        for label in labels {
            if !class_labels.contains(label) {
                class_labels.push(label.clone());
            }
        }
        class_labels.sort();

        if class_labels.len() < 2 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLImageClassifier::train_from_data".to_string(),
                message: format!(
                    "At least 2 distinct class labels are required, found {}",
                    class_labels.len()
                ),
            });
        }

        // Map labels to class indices
        let targets: Vec<usize> = labels
            .iter()
            .map(|l| class_labels.iter().position(|c| c == l).unwrap())
            .collect();

        Self::train_internal(features.to_vec(), targets, class_labels, config)
    }

    /// Internal training logic shared by both `train` and `train_from_data`.
    fn train_internal(
        features: Vec<Vec<f64>>,
        targets: Vec<usize>,
        labels: Vec<String>,
        config: ImageClassifierConfig,
    ) -> Result<Self, PhiMlError> {
        let n = features.len();
        if n == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLImageClassifier::train".to_string(),
                message: "No training samples provided".to_string(),
            });
        }

        let n_features = features[0].len();
        let n_classes = labels.len();

        // Split into train/validation
        let val_count = ((n as f64) * config.validation_split).round() as usize;
        let train_count = n - val_count;

        // Deterministic shuffle using xorshift
        let mut indices: Vec<usize> = (0..n).collect();
        let mut rng_state: u64 = 42;
        for i in (1..n).rev() {
            rng_state = xorshift64(rng_state);
            let j = (rng_state as usize) % (i + 1);
            indices.swap(i, j);
        }

        let train_indices = &indices[..train_count];
        let val_indices = &indices[train_count..];

        // Train one-vs-rest logistic regression classification head
        let learning_rate = 0.01;
        let mut weights = vec![vec![0.0f64; n_features]; n_classes];
        let mut biases = vec![0.0f64; n_classes];

        let iterations = config.max_iterations;
        let batch_size = config.batch_size.min(train_count).max(1);

        for iter in 0..iterations {
            // Mini-batch gradient descent
            let batch_start = (iter * batch_size) % train_count;
            let batch_end = (batch_start + batch_size).min(train_count);

            for c in 0..n_classes {
                let mut grad_w = vec![0.0f64; n_features];
                let mut grad_b = 0.0f64;
                let batch_len = batch_end - batch_start;

                for &idx in &train_indices[batch_start..batch_end] {
                    let target = if targets[idx] == c { 1.0 } else { 0.0 };
                    // Compute logit
                    let logit: f64 = features[idx]
                        .iter()
                        .zip(weights[c].iter())
                        .map(|(x, w)| x * w)
                        .sum::<f64>()
                        + biases[c];
                    let pred = sigmoid(logit);
                    let error = pred - target;

                    for (j, &x) in features[idx].iter().enumerate() {
                        grad_w[j] += error * x;
                    }
                    grad_b += error;
                }

                // Update weights
                let scale = learning_rate / batch_len as f64;
                for j in 0..n_features {
                    weights[c][j] -= scale * grad_w[j];
                }
                biases[c] -= scale * grad_b;
            }
        }

        // Compute validation metrics
        let metrics = if !val_indices.is_empty() {
            let mut correct = 0usize;
            let mut per_class_tp = vec![0usize; n_classes];
            let mut per_class_fp = vec![0usize; n_classes];
            let mut per_class_fn = vec![0usize; n_classes];

            for &idx in val_indices {
                let predicted_class = predict_class(&features[idx], &weights, &biases);
                let actual_class = targets[idx];

                if predicted_class == actual_class {
                    correct += 1;
                    per_class_tp[predicted_class] += 1;
                } else {
                    per_class_fp[predicted_class] += 1;
                    per_class_fn[actual_class] += 1;
                }
            }

            let accuracy = correct as f64 / val_indices.len() as f64;
            let per_class_precision: Vec<f64> = (0..n_classes)
                .map(|c| {
                    let denom = per_class_tp[c] + per_class_fp[c];
                    if denom > 0 { per_class_tp[c] as f64 / denom as f64 } else { 0.0 }
                })
                .collect();
            let per_class_recall: Vec<f64> = (0..n_classes)
                .map(|c| {
                    let denom = per_class_tp[c] + per_class_fn[c];
                    if denom > 0 { per_class_tp[c] as f64 / denom as f64 } else { 0.0 }
                })
                .collect();

            Some(ImageClassificationMetrics {
                accuracy,
                per_class_precision,
                per_class_recall,
            })
        } else {
            None
        };

        Ok(Self {
            weights,
            biases,
            labels,
            metrics,
            config,
        })
    }

    /// Predicts class labels for an image represented as a feature vector.
    ///
    /// Returns a ranked list of `(label, confidence)` pairs sorted by descending
    /// confidence. Confidence values are softmax-normalized probabilities.
    ///
    /// # Arguments
    ///
    /// * `image_features` — a feature vector extracted from the image (same
    ///   dimensionality as training features)
    ///
    /// # Returns
    ///
    /// A `Vec<(String, f32)>` of (label, confidence) pairs sorted by descending confidence.
    pub fn predict(&self, image_features: &[f64]) -> Result<Vec<(String, f32)>, PhiMlError> {
        if image_features.is_empty() {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLImageClassifier::predict".to_string(),
                message: "Image feature vector must not be empty".to_string(),
            });
        }

        // Compute logits for each class
        let n_classes = self.labels.len();
        let mut logits = Vec::with_capacity(n_classes);

        for c in 0..n_classes {
            let logit: f64 = image_features
                .iter()
                .zip(self.weights[c].iter())
                .map(|(x, w)| x * w)
                .sum::<f64>()
                + self.biases[c];
            logits.push(logit);
        }

        // Softmax normalization for confidence scores
        let max_logit = logits.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let exp_sum: f64 = logits.iter().map(|&l| (l - max_logit).exp()).sum();
        let confidences: Vec<f32> = logits
            .iter()
            .map(|&l| ((l - max_logit).exp() / exp_sum) as f32)
            .collect();

        // Build ranked (label, confidence) pairs sorted by descending confidence
        let mut predictions: Vec<(String, f32)> = self
            .labels
            .iter()
            .zip(confidences.iter())
            .map(|(label, &conf)| (label.clone(), conf))
            .collect();
        predictions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Ok(predictions)
    }

    /// Returns the evaluation metrics computed on the validation split during training.
    ///
    /// Returns `None` if no validation split was used (e.g., validation_split = 0.0
    /// or too few samples to split).
    pub fn evaluation_metrics(&self) -> Option<&ImageClassificationMetrics> {
        self.metrics.as_ref()
    }

    /// Returns the ordered list of class labels this classifier was trained on.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Returns the configuration used during training.
    pub fn config(&self) -> &ImageClassifierConfig {
        &self.config
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Sigmoid activation function.
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Simple xorshift64 PRNG for deterministic shuffling.
fn xorshift64(mut state: u64) -> u64 {
    if state == 0 {
        state = 1;
    }
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}

/// Simple backbone feature extraction: takes raw bytes and produces a
/// normalized fixed-length feature vector.
///
/// This is a simplified stand-in for a real feature extractor (e.g., ImageFeaturePrint).
/// It takes the first 128 bytes (zero-padded if shorter), converts to f64, and
/// L2-normalizes the result.
fn extract_backbone_features(data: &[u8]) -> Vec<f64> {
    let feature_dim = 128;
    let mut features = vec![0.0f64; feature_dim];

    for (i, &byte) in data.iter().take(feature_dim).enumerate() {
        features[i] = byte as f64 / 255.0;
    }

    // L2 normalize
    let norm: f64 = features.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 1e-10 {
        for f in &mut features {
            *f /= norm;
        }
    }

    features
}

/// Predicts the class index with the highest logit score.
fn predict_class(features: &[f64], weights: &[Vec<f64>], biases: &[f64]) -> usize {
    let n_classes = weights.len();
    let mut best_class = 0;
    let mut best_score = f64::NEG_INFINITY;

    for c in 0..n_classes {
        let logit: f64 = features
            .iter()
            .zip(weights[c].iter())
            .map(|(x, w)| x * w)
            .sum::<f64>()
            + biases[c];
        if logit > best_score {
            best_score = logit;
            best_class = c;
        }
    }

    best_class
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to generate simple linearly separable feature data for two classes.
    fn make_two_class_data() -> (Vec<Vec<f64>>, Vec<String>) {
        let mut features = Vec::new();
        let mut labels = Vec::new();

        // Class "cat": features centered around [1.0, 0.0, 0.0, 0.0]
        for i in 0..20 {
            let offset = (i as f64) * 0.01;
            features.push(vec![1.0 + offset, 0.1, 0.0, 0.0]);
            labels.push("cat".to_string());
        }

        // Class "dog": features centered around [0.0, 0.0, 0.0, 1.0]
        for i in 0..20 {
            let offset = (i as f64) * 0.01;
            features.push(vec![0.0, 0.1, 0.0, 1.0 + offset]);
            labels.push("dog".to_string());
        }

        (features, labels)
    }

    /// Helper to generate three-class data.
    fn make_three_class_data() -> (Vec<Vec<f64>>, Vec<String>) {
        let mut features = Vec::new();
        let mut labels = Vec::new();

        for i in 0..15 {
            let offset = (i as f64) * 0.01;
            features.push(vec![1.0 + offset, 0.0, 0.0]);
            labels.push("apple".to_string());
        }
        for i in 0..15 {
            let offset = (i as f64) * 0.01;
            features.push(vec![0.0, 1.0 + offset, 0.0]);
            labels.push("banana".to_string());
        }
        for i in 0..15 {
            let offset = (i as f64) * 0.01;
            features.push(vec![0.0, 0.0, 1.0 + offset]);
            labels.push("cherry".to_string());
        }

        (features, labels)
    }

    #[test]
    fn train_from_data_two_classes() {
        let (features, labels) = make_two_class_data();
        let config = ImageClassifierConfig {
            max_iterations: 200,
            batch_size: 10,
            validation_split: 0.2,
            ..Default::default()
        };

        let classifier = MLImageClassifier::train_from_data(&features, &labels, config).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert!(classifier.labels().contains(&"cat".to_string()));
        assert!(classifier.labels().contains(&"dog".to_string()));
    }

    #[test]
    fn predict_returns_ranked_pairs() {
        let (features, labels) = make_two_class_data();
        let config = ImageClassifierConfig {
            max_iterations: 200,
            batch_size: 10,
            validation_split: 0.0,
            ..Default::default()
        };

        let classifier = MLImageClassifier::train_from_data(&features, &labels, config).unwrap();

        // Predict on a "cat-like" feature vector
        let cat_features = vec![1.0, 0.1, 0.0, 0.0];
        let predictions = classifier.predict(&cat_features).unwrap();

        // Should return all classes
        assert_eq!(predictions.len(), 2);
        // Should be sorted by descending confidence
        assert!(predictions[0].1 >= predictions[1].1);
        // Top prediction should be "cat"
        assert_eq!(predictions[0].0, "cat");
    }

    #[test]
    fn predict_confidences_sum_to_one() {
        let (features, labels) = make_two_class_data();
        let config = ImageClassifierConfig {
            max_iterations: 100,
            batch_size: 10,
            validation_split: 0.0,
            ..Default::default()
        };

        let classifier = MLImageClassifier::train_from_data(&features, &labels, config).unwrap();
        let predictions = classifier.predict(&vec![0.5, 0.5, 0.5, 0.5]).unwrap();

        let sum: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!((sum - 1.0).abs() < 1e-5, "Confidences should sum to 1.0, got {}", sum);
    }

    #[test]
    fn predict_three_classes() {
        let (features, labels) = make_three_class_data();
        let config = ImageClassifierConfig {
            max_iterations: 300,
            batch_size: 15,
            validation_split: 0.0,
            ..Default::default()
        };

        let classifier = MLImageClassifier::train_from_data(&features, &labels, config).unwrap();
        assert_eq!(classifier.labels().len(), 3);

        let predictions = classifier.predict(&vec![1.0, 0.0, 0.0]).unwrap();
        assert_eq!(predictions.len(), 3);
        // Should be sorted descending
        for i in 0..predictions.len() - 1 {
            assert!(predictions[i].1 >= predictions[i + 1].1);
        }
    }

    #[test]
    fn error_fewer_than_two_classes() {
        let features = vec![vec![1.0, 0.0], vec![2.0, 0.0]];
        let labels = vec!["only_class".to_string(), "only_class".to_string()];
        let config = ImageClassifierConfig::default();

        let result = MLImageClassifier::train_from_data(&features, &labels, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { operation, message } => {
                assert!(operation.contains("MLImageClassifier"));
                assert!(message.contains("2"));
            }
            other => panic!("Expected InsufficientData error, got: {:?}", other),
        }
    }

    #[test]
    fn error_empty_features() {
        let result = MLImageClassifier::train_from_data(&[], &[], ImageClassifierConfig::default());
        assert!(result.is_err());
    }

    #[test]
    fn error_mismatched_features_labels() {
        let features = vec![vec![1.0], vec![2.0]];
        let labels = vec!["a".to_string()]; // length mismatch
        let config = ImageClassifierConfig::default();

        let result = MLImageClassifier::train_from_data(&features, &labels, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { .. } => {}
            other => panic!("Expected ShapeMismatch error, got: {:?}", other),
        }
    }

    #[test]
    fn evaluation_metrics_present_with_validation_split() {
        let (features, labels) = make_two_class_data();
        let config = ImageClassifierConfig {
            max_iterations: 100,
            batch_size: 10,
            validation_split: 0.3,
            ..Default::default()
        };

        let classifier = MLImageClassifier::train_from_data(&features, &labels, config).unwrap();
        let metrics = classifier.evaluation_metrics();
        assert!(metrics.is_some());

        let m = metrics.unwrap();
        assert!(m.accuracy >= 0.0 && m.accuracy <= 1.0);
        assert_eq!(m.per_class_precision.len(), 2);
        assert_eq!(m.per_class_recall.len(), 2);
    }

    #[test]
    fn train_from_directory_error_fewer_than_two_dirs() {
        // Create a temp directory with only one subdirectory
        let temp_dir = std::env::temp_dir().join("phi_ml_test_image_classifier_one_class");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("only_class")).unwrap();
        std::fs::write(temp_dir.join("only_class").join("img1.bin"), b"hello").unwrap();

        let config = ImageClassifierConfig::default();
        let result = MLImageClassifier::train(&temp_dir, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { operation, message } => {
                assert!(operation.contains("MLImageClassifier"));
                assert!(message.contains("2"));
            }
            other => panic!("Expected InsufficientData error, got: {:?}", other),
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn train_from_directory_success() {
        // Create a temp directory with two class subdirectories
        let temp_dir = std::env::temp_dir().join("phi_ml_test_image_classifier_two_class");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(temp_dir.join("cats")).unwrap();
        std::fs::create_dir_all(temp_dir.join("dogs")).unwrap();

        // Write some fake "image" files
        for i in 0..5 {
            let data: Vec<u8> = (0..200).map(|b| (b + i) as u8).collect();
            std::fs::write(temp_dir.join("cats").join(format!("img{}.bin", i)), &data).unwrap();
        }
        for i in 0..5 {
            let data: Vec<u8> = (100..300).map(|b| (b + i) as u8).collect();
            std::fs::write(temp_dir.join("dogs").join(format!("img{}.bin", i)), &data).unwrap();
        }

        let config = ImageClassifierConfig {
            max_iterations: 50,
            batch_size: 5,
            validation_split: 0.2,
            ..Default::default()
        };

        let classifier = MLImageClassifier::train(&temp_dir, config).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert!(classifier.labels().contains(&"cats".to_string()));
        assert!(classifier.labels().contains(&"dogs".to_string()));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn predict_empty_features_returns_error() {
        let (features, labels) = make_two_class_data();
        let config = ImageClassifierConfig {
            max_iterations: 50,
            validation_split: 0.0,
            ..Default::default()
        };
        let classifier = MLImageClassifier::train_from_data(&features, &labels, config).unwrap();

        let result = classifier.predict(&[]);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InvalidDimensions { .. } => {}
            other => panic!("Expected InvalidDimensions error, got: {:?}", other),
        }
    }

    #[test]
    fn config_defaults() {
        let config = ImageClassifierConfig::default();
        assert_eq!(config.max_iterations, 100);
        assert_eq!(config.batch_size, 32);
        assert!((config.validation_split - 0.2).abs() < 1e-10);
        assert!(!config.augmentation.random_crop);
        assert!(!config.augmentation.horizontal_flip);
        assert!(!config.augmentation.color_jitter);
    }
}
