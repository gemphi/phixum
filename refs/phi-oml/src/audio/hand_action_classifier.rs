//! Hand action classification task model.
//!
//! Provides `MLHandActionClassifier` — a classifier for hand gesture sequence
//! classification. It classifies hand gestures performed across a temporal sequence
//! of hand landmark frames (each frame containing 21 landmarks × 3 coords = 63 values).
//!
//! # Input Format
//!
//! Each training sample is a hand pose sequence `[frames × 63]` where each frame
//! contains flattened hand landmark positions. The classifier aggregates temporal
//! features (mean per dimension) and trains a logistic regression head.

use crate::error::PhiMlError;

// ─── Constants ──────────────────────────────────────────────────────────────

/// Expected feature dimension per frame: 21 landmarks × 3 coordinates.
pub const HAND_FRAME_DIM: usize = 63;

// ─── MLHandActionClassifier ─────────────────────────────────────────────────

/// Hand gesture sequence classifier.
///
/// Classifies hand gestures from temporal sequences of hand landmark frames.
/// Each frame contains 63 values (21 landmarks × 3 coordinates). The classifier
/// aggregates features across the sequence (mean per dimension) and uses logistic
/// regression for classification.
///
/// # Example
///
/// ```ignore
/// use phi_oml::audio::MLHandActionClassifier;
///
/// // Each sample: (hand_pose_sequence [frames x 63], label)
/// let data = vec![
///     (vec![vec![0.1; 63]; 20], "swipe_left".to_string()),
///     (vec![vec![0.9; 63]; 20], "swipe_right".to_string()),
/// ];
/// let classifier = MLHandActionClassifier::train(&data).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct MLHandActionClassifier {
    /// Per-class weight vectors for the classification head.
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Ordered list of class labels.
    labels: Vec<String>,
}

impl MLHandActionClassifier {
    /// Trains a hand action classifier on labeled hand pose sequence data.
    ///
    /// # Arguments
    ///
    /// * `data` — Slice of (hand_pose_sequence, label) pairs where hand_pose_sequence
    ///   is a `Vec<Vec<f64>>` of shape `[frames, 63]`.
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if fewer than 2 distinct labels.
    /// - Returns `PhiMlError::ShapeMismatch` if any frame does not have exactly
    ///   63 dimensions.
    pub fn train(data: &[(Vec<Vec<f64>>, String)]) -> Result<Self, PhiMlError> {
        if data.is_empty() {
            return Err(PhiMlError::InsufficientData {
                operation: "MLHandActionClassifier::train".to_string(),
                message: "Training data must not be empty".to_string(),
            });
        }

        // Validate frame dimensions
        for (i, (sequence, _)) in data.iter().enumerate() {
            for (f, frame) in sequence.iter().enumerate() {
                if frame.len() != HAND_FRAME_DIM {
                    return Err(PhiMlError::ShapeMismatch {
                        operation: "MLHandActionClassifier::train".to_string(),
                        message: format!(
                            "Sample {} frame {} has {} dimensions, expected {} (21 landmarks × 3)",
                            i, f, frame.len(), HAND_FRAME_DIM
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
                operation: "MLHandActionClassifier::train".to_string(),
                message: format!(
                    "Training data must contain at least 2 distinct labels (found {})",
                    labels.len()
                ),
            });
        }

        // Extract features: aggregate sequence features (mean per dimension)
        let features: Vec<Vec<f64>> = data
            .iter()
            .map(|(sequence, _)| aggregate_hand_sequence_features(sequence))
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

        let mut weights = vec![vec![0.0f64; HAND_FRAME_DIM]; n_classes];
        let mut biases = vec![0.0f64; n_classes];

        for class_idx in 0..n_classes {
            let binary_targets: Vec<f64> = targets
                .iter()
                .map(|&t| if t == class_idx { 1.0 } else { 0.0 })
                .collect();

            for _ in 0..n_iterations {
                let mut grad_w = vec![0.0f64; HAND_FRAME_DIM];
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

                    for j in 0..HAND_FRAME_DIM {
                        grad_w[j] += error * features[i][j];
                    }
                    grad_b += error;
                }

                let scale = learning_rate / n_samples as f64;
                for j in 0..HAND_FRAME_DIM {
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

    /// Predicts hand action labels for the given hand pose sequence.
    ///
    /// Returns a ranked list of (label, confidence) pairs sorted by descending confidence.
    ///
    /// # Arguments
    ///
    /// * `hand_sequence` — A slice of frames, each frame being a `Vec<f64>` of
    ///   63 values (21 landmarks × 3 coordinates).
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::ShapeMismatch` if any frame does not have exactly
    /// 63 dimensions.
    pub fn predict(
        &self,
        hand_sequence: &[Vec<f64>],
    ) -> Result<Vec<(String, f32)>, PhiMlError> {
        // Validate frame dimensions
        for (i, frame) in hand_sequence.iter().enumerate() {
            if frame.len() != HAND_FRAME_DIM {
                return Err(PhiMlError::ShapeMismatch {
                    operation: "MLHandActionClassifier::predict".to_string(),
                    message: format!(
                        "Frame {} has {} dimensions, expected {} (21 landmarks × 3)",
                        i, frame.len(), HAND_FRAME_DIM
                    ),
                });
            }
        }

        let features = aggregate_hand_sequence_features(hand_sequence);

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

/// Aggregates hand pose sequence features by computing the mean per dimension.
///
/// For a sequence of `[frames, 63]`, produces a feature vector of length 63
/// where each element is the mean value of that dimension across all frames.
fn aggregate_hand_sequence_features(sequence: &[Vec<f64>]) -> Vec<f64> {
    let mut features = vec![0.0f64; HAND_FRAME_DIM];

    if sequence.is_empty() {
        return features;
    }

    let n_frames = sequence.len() as f64;

    for frame in sequence {
        for (j, &val) in frame.iter().enumerate().take(HAND_FRAME_DIM) {
            features[j] += val;
        }
    }

    for f in features.iter_mut() {
        *f /= n_frames;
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

    fn make_hand_sequence(value: f64, frames: usize) -> Vec<Vec<f64>> {
        vec![vec![value; HAND_FRAME_DIM]; frames]
    }

    #[test]
    fn test_train_basic() {
        let data = vec![
            (make_hand_sequence(0.1, 20), "swipe_left".to_string()),
            (make_hand_sequence(0.1, 20), "swipe_left".to_string()),
            (make_hand_sequence(0.9, 20), "swipe_right".to_string()),
            (make_hand_sequence(0.9, 20), "swipe_right".to_string()),
        ];

        let classifier = MLHandActionClassifier::train(&data).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert!(classifier.labels().contains(&"swipe_left".to_string()));
        assert!(classifier.labels().contains(&"swipe_right".to_string()));
    }

    #[test]
    fn test_train_wrong_frame_dim() {
        let data = vec![
            (vec![vec![0.1; 30]; 20], "a".to_string()), // Wrong dim (30 instead of 63)
            (vec![vec![0.9; 63]; 20], "b".to_string()),
        ];

        let result = MLHandActionClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLHandActionClassifier::train");
                assert!(message.contains("30 dimensions"));
                assert!(message.contains("expected 63"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_train_insufficient_labels() {
        let data = vec![
            (make_hand_sequence(0.1, 20), "only_one".to_string()),
            (make_hand_sequence(0.5, 20), "only_one".to_string()),
        ];

        let result = MLHandActionClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_train_empty_data() {
        let data: Vec<(Vec<Vec<f64>>, String)> = vec![];
        let result = MLHandActionClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_returns_ranked_results() {
        let data = vec![
            (make_hand_sequence(0.1, 20), "pinch".to_string()),
            (make_hand_sequence(0.1, 20), "pinch".to_string()),
            (make_hand_sequence(0.1, 20), "pinch".to_string()),
            (make_hand_sequence(0.9, 20), "spread".to_string()),
            (make_hand_sequence(0.9, 20), "spread".to_string()),
            (make_hand_sequence(0.9, 20), "spread".to_string()),
        ];

        let classifier = MLHandActionClassifier::train(&data).unwrap();
        let predictions = classifier
            .predict(&make_hand_sequence(0.1, 20))
            .unwrap();

        assert_eq!(predictions.len(), 2);
        assert!(predictions[0].1 >= predictions[1].1);
        let total: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!((total - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_predict_wrong_frame_dim() {
        let data = vec![
            (make_hand_sequence(0.1, 20), "a".to_string()),
            (make_hand_sequence(0.9, 20), "b".to_string()),
        ];

        let classifier = MLHandActionClassifier::train(&data).unwrap();

        // Predict with wrong dimension
        let wrong_seq = vec![vec![0.5; 30]; 20]; // 30 instead of 63
        let result = classifier.predict(&wrong_seq);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLHandActionClassifier::predict");
                assert!(message.contains("30 dimensions"));
                assert!(message.contains("expected 63"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_empty_sequence() {
        let data = vec![
            (make_hand_sequence(0.1, 20), "a".to_string()),
            (make_hand_sequence(0.9, 20), "b".to_string()),
        ];

        let classifier = MLHandActionClassifier::train(&data).unwrap();

        // Empty sequence should produce predictions (features will be zeros)
        let empty_seq: Vec<Vec<f64>> = vec![];
        let predictions = classifier.predict(&empty_seq).unwrap();
        assert_eq!(predictions.len(), 2);
    }

    #[test]
    fn test_variable_sequence_lengths() {
        let data = vec![
            (make_hand_sequence(0.1, 10), "tap".to_string()),
            (make_hand_sequence(0.1, 30), "tap".to_string()),
            (make_hand_sequence(0.9, 15), "wave".to_string()),
            (make_hand_sequence(0.9, 25), "wave".to_string()),
        ];

        let classifier = MLHandActionClassifier::train(&data).unwrap();
        assert_eq!(classifier.labels().len(), 2);

        // Predict with different length
        let predictions = classifier
            .predict(&make_hand_sequence(0.1, 5))
            .unwrap();
        assert_eq!(predictions.len(), 2);
    }
}
