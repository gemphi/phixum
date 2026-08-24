//! Hand pose classification task model.
//!
//! Provides `MLHandPoseClassifier` — a classifier that categorizes hand pose
//! configurations from detected hand landmark positions (21 landmarks per hand).
//!
//! # Input Format
//!
//! Each hand pose is represented as 21 `[f32; 3]` landmarks (x, y, z coordinates)
//! corresponding to the standard hand skeleton joints. The classifier flattens
//! these into a 63-dimensional feature vector and trains a logistic regression head.

use crate::error::PhiMlError;

// ─── Constants ──────────────────────────────────────────────────────────────

/// Expected number of hand landmarks (standard hand skeleton).
pub const HAND_LANDMARK_COUNT: usize = 21;

/// Feature dimension: 21 landmarks × 3 coordinates (x, y, z).
const FEATURE_DIM: usize = HAND_LANDMARK_COUNT * 3;

// ─── MLHandPoseClassifier ───────────────────────────────────────────────────

/// Hand pose classifier using 21-landmark input.
///
/// Classifies hand pose configurations from detected hand landmark positions.
/// Each hand is represented as 21 3D landmarks, which are flattened into a
/// 63-dimensional feature vector for classification.
///
/// # Example
///
/// ```ignore
/// use phi_oml::audio::MLHandPoseClassifier;
///
/// let data = vec![
///     (vec![[0.0f32; 3]; 21], "open_palm".to_string()),
///     (vec![[1.0f32; 3]; 21], "fist".to_string()),
/// ];
/// let classifier = MLHandPoseClassifier::train(&data).unwrap();
/// let predictions = classifier.predict(&[[0.0f32; 3]; 21]).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct MLHandPoseClassifier {
    /// Per-class weight vectors for the classification head.
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Ordered list of class labels.
    labels: Vec<String>,
}

impl MLHandPoseClassifier {
    /// Trains a hand pose classifier on labeled landmark data.
    ///
    /// # Arguments
    ///
    /// * `data` — Slice of (hand_landmarks, label) pairs where hand_landmarks is
    ///   a `Vec<[f32; 3]>` of exactly 21 landmark positions.
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if fewer than 2 distinct labels.
    /// - Returns `PhiMlError::ShapeMismatch` if any sample does not have exactly
    ///   21 landmarks.
    pub fn train(data: &[(Vec<[f32; 3]>, String)]) -> Result<Self, PhiMlError> {
        // Validate landmark counts
        for (i, (landmarks, _)) in data.iter().enumerate() {
            if landmarks.len() != HAND_LANDMARK_COUNT {
                return Err(PhiMlError::ShapeMismatch {
                    operation: "MLHandPoseClassifier::train".to_string(),
                    message: format!(
                        "Sample {} has {} landmarks, expected {}",
                        i, landmarks.len(), HAND_LANDMARK_COUNT
                    ),
                });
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
                operation: "MLHandPoseClassifier::train".to_string(),
                message: format!(
                    "Training data must contain at least 2 distinct labels (found {})",
                    labels.len()
                ),
            });
        }

        // Extract features: flatten 21 landmarks × 3 coords = 63 features
        let features: Vec<Vec<f64>> = data
            .iter()
            .map(|(landmarks, _)| flatten_landmarks(landmarks))
            .collect();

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

        let mut weights = vec![vec![0.0f64; FEATURE_DIM]; n_classes];
        let mut biases = vec![0.0f64; n_classes];

        for class_idx in 0..n_classes {
            let binary_targets: Vec<f64> = targets
                .iter()
                .map(|&t| if t == class_idx { 1.0 } else { 0.0 })
                .collect();

            for _ in 0..n_iterations {
                let mut grad_w = vec![0.0f64; FEATURE_DIM];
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

                    for j in 0..FEATURE_DIM {
                        grad_w[j] += error * features[i][j];
                    }
                    grad_b += error;
                }

                let scale = learning_rate / n_samples as f64;
                for j in 0..FEATURE_DIM {
                    weights[class_idx][j] -= scale * grad_w[j];
                }
                biases[class_idx] -= scale * grad_b;
            }
        }

        Ok(Self {
            weights,
            biases,
            labels,
        })
    }

    /// Predicts hand pose labels for the given landmarks.
    ///
    /// Returns a ranked list of (pose_label, confidence) pairs sorted by descending
    /// confidence.
    ///
    /// # Arguments
    ///
    /// * `landmarks` — A slice of exactly 21 `[f32; 3]` landmark positions.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::ShapeMismatch` if the landmark count is not 21.
    pub fn predict(&self, landmarks: &[[f32; 3]]) -> Result<Vec<(String, f32)>, PhiMlError> {
        if landmarks.len() != HAND_LANDMARK_COUNT {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLHandPoseClassifier::predict".to_string(),
                message: format!(
                    "Input has {} landmarks, expected {}",
                    landmarks.len(), HAND_LANDMARK_COUNT
                ),
            });
        }

        let features = flatten_landmarks(landmarks);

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
}

// ─── Feature Extraction ─────────────────────────────────────────────────────

/// Flattens 21 landmarks × 3 coordinates into a 63-dimensional feature vector.
fn flatten_landmarks(landmarks: &[[f32; 3]]) -> Vec<f64> {
    let mut features = Vec::with_capacity(FEATURE_DIM);
    for landmark in landmarks {
        features.push(landmark[0] as f64);
        features.push(landmark[1] as f64);
        features.push(landmark[2] as f64);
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

    fn make_landmarks(value: f32) -> Vec<[f32; 3]> {
        vec![[value; 3]; HAND_LANDMARK_COUNT]
    }

    #[test]
    fn test_train_basic() {
        let data = vec![
            (make_landmarks(0.0), "open_palm".to_string()),
            (make_landmarks(0.0), "open_palm".to_string()),
            (make_landmarks(1.0), "fist".to_string()),
            (make_landmarks(1.0), "fist".to_string()),
        ];

        let classifier = MLHandPoseClassifier::train(&data).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert!(classifier.labels().contains(&"open_palm".to_string()));
        assert!(classifier.labels().contains(&"fist".to_string()));
    }

    #[test]
    fn test_train_wrong_landmark_count() {
        let data = vec![
            (vec![[0.0f32; 3]; 10], "a".to_string()), // Only 10 landmarks
            (vec![[1.0f32; 3]; 21], "b".to_string()),
        ];

        let result = MLHandPoseClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLHandPoseClassifier::train");
                assert!(message.contains("10 landmarks"));
                assert!(message.contains("expected 21"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_train_insufficient_labels() {
        let data = vec![
            (make_landmarks(0.0), "only_one".to_string()),
            (make_landmarks(0.5), "only_one".to_string()),
        ];

        let result = MLHandPoseClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_returns_ranked_results() {
        let data = vec![
            (make_landmarks(0.0), "open".to_string()),
            (make_landmarks(0.0), "open".to_string()),
            (make_landmarks(0.0), "open".to_string()),
            (make_landmarks(1.0), "closed".to_string()),
            (make_landmarks(1.0), "closed".to_string()),
            (make_landmarks(1.0), "closed".to_string()),
        ];

        let classifier = MLHandPoseClassifier::train(&data).unwrap();
        let predictions = classifier.predict(&make_landmarks(0.0)).unwrap();

        assert_eq!(predictions.len(), 2);
        assert!(predictions[0].1 >= predictions[1].1);
        let total: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!((total - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_predict_wrong_landmark_count() {
        let data = vec![
            (make_landmarks(0.0), "a".to_string()),
            (make_landmarks(1.0), "b".to_string()),
        ];

        let classifier = MLHandPoseClassifier::train(&data).unwrap();

        let result = classifier.predict(&[[0.0f32; 3]; 15]); // Wrong count
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLHandPoseClassifier::predict");
                assert!(message.contains("15 landmarks"));
                assert!(message.contains("expected 21"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }
}
