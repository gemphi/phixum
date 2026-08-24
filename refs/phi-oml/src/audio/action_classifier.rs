//! Action classification task model.
//!
//! Provides `MLActionClassifier` — a classifier for body pose sequence classification.
//! It classifies actions performed across a temporal sequence of body pose frames
//! by aggregating per-joint features (mean position per joint) across the sequence.
//!
//! # Input Format
//!
//! Each training sample is a pose sequence `[frames × joints*3]` where each frame
//! contains flattened joint positions. The classifier aggregates temporal features
//! (mean per joint dimension) and trains a logistic regression head.

use crate::error::PhiMlError;

// ─── MLActionClassifier ─────────────────────────────────────────────────────

/// Body pose sequence action classifier.
///
/// Classifies actions from temporal sequences of body pose frames. Each frame
/// contains flattened joint positions (e.g., 17 joints × 3 coords = 51 values).
/// The classifier aggregates features across the sequence (mean per dimension)
/// and uses logistic regression for classification.
///
/// # Example
///
/// ```ignore
/// use phi_oml::audio::MLActionClassifier;
///
/// // Each sample: (pose_sequence [frames x joints*3], label)
/// let data = vec![
///     (vec![vec![0.1; 51]; 30], "walking".to_string()),
///     (vec![vec![0.9; 51]; 30], "jumping".to_string()),
/// ];
/// let classifier = MLActionClassifier::train(&data).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct MLActionClassifier {
    /// Per-class weight vectors for the classification head.
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Ordered list of class labels.
    labels: Vec<String>,
    /// Number of features (joint dimensions) per frame.
    n_joint_dims: usize,
}

impl MLActionClassifier {
    /// Trains an action classifier on labeled pose sequence data.
    ///
    /// # Arguments
    ///
    /// * `data` — Slice of (pose_sequence, label) pairs where pose_sequence is
    ///   a `Vec<Vec<f64>>` of shape `[frames, joints*3]`.
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if fewer than 2 distinct labels.
    /// - Returns `PhiMlError::InsufficientData` if any sample has zero frames.
    pub fn train(data: &[(Vec<Vec<f64>>, String)]) -> Result<Self, PhiMlError> {
        if data.is_empty() {
            return Err(PhiMlError::InsufficientData {
                operation: "MLActionClassifier::train".to_string(),
                message: "Training data must not be empty".to_string(),
            });
        }

        // Determine joint dimensions from first non-empty sample
        let n_joint_dims = data
            .iter()
            .find_map(|(seq, _)| seq.first().map(|frame| frame.len()))
            .unwrap_or(0);

        if n_joint_dims == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLActionClassifier::train".to_string(),
                message: "Training samples must have at least one frame with non-zero dimensions".to_string(),
            });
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
                operation: "MLActionClassifier::train".to_string(),
                message: format!(
                    "Training data must contain at least 2 distinct labels (found {})",
                    labels.len()
                ),
            });
        }

        // Extract features: aggregate sequence features (mean per joint dimension)
        let features: Vec<Vec<f64>> = data
            .iter()
            .map(|(sequence, _)| aggregate_sequence_features(sequence, n_joint_dims))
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

        let mut weights = vec![vec![0.0f64; n_joint_dims]; n_classes];
        let mut biases = vec![0.0f64; n_classes];

        for class_idx in 0..n_classes {
            let binary_targets: Vec<f64> = targets
                .iter()
                .map(|&t| if t == class_idx { 1.0 } else { 0.0 })
                .collect();

            for _ in 0..n_iterations {
                let mut grad_w = vec![0.0f64; n_joint_dims];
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

                    for j in 0..n_joint_dims {
                        grad_w[j] += error * features[i][j];
                    }
                    grad_b += error;
                }

                let scale = learning_rate / n_samples as f64;
                for j in 0..n_joint_dims {
                    weights[class_idx][j] -= scale * grad_w[j];
                }
                biases[class_idx] -= scale * grad_b;
            }
        }

        Ok(Self {
            weights,
            biases,
            labels,
            n_joint_dims,
        })
    }

    /// Predicts action labels for the given pose sequence.
    ///
    /// Returns a ranked list of (label, confidence) pairs sorted by descending confidence.
    ///
    /// # Arguments
    ///
    /// * `pose_sequence` — A slice of frames, each frame being a `Vec<f64>` of
    ///   flattened joint positions.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::ShapeMismatch` if any frame's dimension does not match
    /// the expected joint dimension count from training.
    pub fn predict(
        &self,
        pose_sequence: &[Vec<f64>],
    ) -> Result<Vec<(String, f32)>, PhiMlError> {
        // Validate frame dimensions
        for (i, frame) in pose_sequence.iter().enumerate() {
            if frame.len() != self.n_joint_dims {
                return Err(PhiMlError::ShapeMismatch {
                    operation: "MLActionClassifier::predict".to_string(),
                    message: format!(
                        "Frame {} has {} dimensions, expected {}",
                        i, frame.len(), self.n_joint_dims
                    ),
                });
            }
        }

        let features = aggregate_sequence_features(pose_sequence, self.n_joint_dims);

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

    /// Returns the number of joint dimensions per frame.
    pub fn joint_dimensions(&self) -> usize {
        self.n_joint_dims
    }
}

// ─── Feature Extraction ─────────────────────────────────────────────────────

/// Aggregates sequence features by computing the mean per joint dimension.
///
/// For a sequence of `[frames, n_dims]`, produces a feature vector of length `n_dims`
/// where each element is the mean value of that dimension across all frames.
fn aggregate_sequence_features(sequence: &[Vec<f64>], n_dims: usize) -> Vec<f64> {
    let mut features = vec![0.0f64; n_dims];

    if sequence.is_empty() {
        return features;
    }

    let n_frames = sequence.len() as f64;

    for frame in sequence {
        for (j, &val) in frame.iter().enumerate().take(n_dims) {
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

    fn make_pose_sequence(value: f64, frames: usize, dims: usize) -> Vec<Vec<f64>> {
        vec![vec![value; dims]; frames]
    }

    #[test]
    fn test_train_basic() {
        let data = vec![
            (make_pose_sequence(0.1, 30, 51), "walking".to_string()),
            (make_pose_sequence(0.1, 30, 51), "walking".to_string()),
            (make_pose_sequence(0.9, 30, 51), "jumping".to_string()),
            (make_pose_sequence(0.9, 30, 51), "jumping".to_string()),
        ];

        let classifier = MLActionClassifier::train(&data).unwrap();
        assert_eq!(classifier.labels().len(), 2);
        assert_eq!(classifier.joint_dimensions(), 51);
    }

    #[test]
    fn test_train_insufficient_labels() {
        let data = vec![
            (make_pose_sequence(0.1, 30, 51), "only_one".to_string()),
            (make_pose_sequence(0.5, 30, 51), "only_one".to_string()),
        ];

        let result = MLActionClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_train_empty_data() {
        let data: Vec<(Vec<Vec<f64>>, String)> = vec![];
        let result = MLActionClassifier::train(&data);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_returns_ranked_results() {
        let data = vec![
            (make_pose_sequence(0.1, 20, 30), "slow".to_string()),
            (make_pose_sequence(0.1, 20, 30), "slow".to_string()),
            (make_pose_sequence(0.1, 20, 30), "slow".to_string()),
            (make_pose_sequence(0.9, 20, 30), "fast".to_string()),
            (make_pose_sequence(0.9, 20, 30), "fast".to_string()),
            (make_pose_sequence(0.9, 20, 30), "fast".to_string()),
        ];

        let classifier = MLActionClassifier::train(&data).unwrap();
        let predictions = classifier
            .predict(&make_pose_sequence(0.1, 20, 30))
            .unwrap();

        assert_eq!(predictions.len(), 2);
        assert!(predictions[0].1 >= predictions[1].1);
        let total: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!((total - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_predict_dimension_mismatch() {
        let data = vec![
            (make_pose_sequence(0.1, 20, 51), "a".to_string()),
            (make_pose_sequence(0.9, 20, 51), "b".to_string()),
        ];

        let classifier = MLActionClassifier::train(&data).unwrap();

        // Predict with wrong dimension
        let result = classifier.predict(&make_pose_sequence(0.5, 20, 30));
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert_eq!(operation, "MLActionClassifier::predict");
                assert!(message.contains("30 dimensions"));
                assert!(message.contains("expected 51"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_predict_empty_sequence() {
        let data = vec![
            (make_pose_sequence(0.1, 20, 30), "a".to_string()),
            (make_pose_sequence(0.9, 20, 30), "b".to_string()),
        ];

        let classifier = MLActionClassifier::train(&data).unwrap();

        // Empty sequence should produce predictions (features will be zeros)
        let empty_seq: Vec<Vec<f64>> = vec![];
        let predictions = classifier.predict(&empty_seq).unwrap();
        assert_eq!(predictions.len(), 2);
    }

    #[test]
    fn test_variable_sequence_lengths() {
        // Training with different sequence lengths should work
        let data = vec![
            (make_pose_sequence(0.1, 10, 30), "short".to_string()),
            (make_pose_sequence(0.1, 50, 30), "short".to_string()),
            (make_pose_sequence(0.9, 20, 30), "long".to_string()),
            (make_pose_sequence(0.9, 40, 30), "long".to_string()),
        ];

        let classifier = MLActionClassifier::train(&data).unwrap();
        assert_eq!(classifier.labels().len(), 2);

        // Predict with yet another length
        let predictions = classifier
            .predict(&make_pose_sequence(0.1, 15, 30))
            .unwrap();
        assert_eq!(predictions.len(), 2);
    }
}
