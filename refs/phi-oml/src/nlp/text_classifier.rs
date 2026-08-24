//! Text classification task model.
//!
//! `MLTextClassifier` accepts `(text, label)` training pairs and trains a
//! bag-of-words + logistic-regression classification head.  At prediction time
//! it returns a ranked list of `(label, confidence)` pairs sorted by descending
//! confidence.

use std::collections::HashMap;

use crate::error::PhiMlError;

// ─── Internal helpers ────────────────────────────────────────────────────────

/// Tokenise a string by splitting on ASCII whitespace and lowercasing each token.
fn tokenize(text: &str) -> Vec<String> {
    text.split_ascii_whitespace()
        .map(|t| t.to_lowercase())
        .collect()
}

/// Build a vocabulary from a corpus of tokenised documents.
/// Returns a mapping from token → column index (0-based).
fn build_vocabulary<'a>(docs: impl Iterator<Item = &'a [String]>) -> HashMap<String, usize> {
    let mut vocab: HashMap<String, usize> = HashMap::new();
    for tokens in docs {
        for token in tokens {
            let next_id = vocab.len();
            vocab.entry(token.clone()).or_insert(next_id);
        }
    }
    vocab
}

/// Convert a list of tokens into a bag-of-words feature vector of length `vocab_size`.
fn bag_of_words(tokens: &[String], vocab: &HashMap<String, usize>, vocab_size: usize) -> Vec<f32> {
    let mut bow = vec![0.0_f32; vocab_size];
    for token in tokens {
        if let Some(&idx) = vocab.get(token) {
            bow[idx] += 1.0;
        }
    }
    bow
}

/// Compute the softmax of a slice in-place, returning a new `Vec<f32>`.
fn softmax(logits: &[f32]) -> Vec<f32> {
    let max = logits.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|&x| (x - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    if sum == 0.0 {
        vec![1.0 / logits.len() as f32; logits.len()]
    } else {
        exps.iter().map(|&e| e / sum).collect()
    }
}

/// Dot product of two equal-length slices.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

// ─── Logistic-regression classification head ─────────────────────────────────

/// A simple multi-class logistic regression trained with mini-batch gradient descent.
///
/// Weight matrix shape: `[num_classes, vocab_size]`.
/// Bias vector shape:   `[num_classes]`.
struct LogisticHead {
    weights: Vec<Vec<f32>>, // [num_classes][vocab_size]
    biases: Vec<f32>,       // [num_classes]
    num_classes: usize,
    vocab_size: usize,
}

impl LogisticHead {
    fn new(num_classes: usize, vocab_size: usize) -> Self {
        // Xavier-style initialisation: uniform in [-limit, limit]
        let limit = (6.0_f32 / (num_classes + vocab_size) as f32).sqrt();
        let mut weights = Vec::with_capacity(num_classes);
        for c in 0..num_classes {
            let row: Vec<f32> = (0..vocab_size)
                .map(|j| {
                    // Deterministic pseudo-random init using class and feature index
                    let seed = (c * 1_000_003 + j * 7_919) as f32;
                    let val = ((seed.sin() * 43_758.547) % 1.0).abs();
                    val * 2.0 * limit - limit
                })
                .collect();
            weights.push(row);
        }
        Self {
            weights,
            biases: vec![0.0; num_classes],
            num_classes,
            vocab_size,
        }
    }

    /// Forward pass: returns softmax probabilities for each class.
    fn predict_proba(&self, features: &[f32]) -> Vec<f32> {
        let logits: Vec<f32> = (0..self.num_classes)
            .map(|c| dot(&self.weights[c], features) + self.biases[c])
            .collect();
        softmax(&logits)
    }

    /// Train for `epochs` passes over the data using SGD with learning rate `lr`.
    fn train(
        &mut self,
        features: &[Vec<f32>],
        labels: &[usize],
        epochs: usize,
        lr: f32,
    ) {
        let n = features.len();
        for _ in 0..epochs {
            for i in 0..n {
                let proba = self.predict_proba(&features[i]);
                // Gradient of cross-entropy loss w.r.t. logits = (proba - one_hot)
                for c in 0..self.num_classes {
                    let grad = proba[c] - if c == labels[i] { 1.0 } else { 0.0 };
                    for j in 0..self.vocab_size {
                        self.weights[c][j] -= lr * grad * features[i][j];
                    }
                    self.biases[c] -= lr * grad;
                }
            }
        }
    }
}

// ─── Public API ──────────────────────────────────────────────────────────────

/// A text classification model trained on `(text, label)` pairs.
///
/// Internally uses a bag-of-words representation and a logistic regression
/// classification head trained with stochastic gradient descent.
///
/// # Example
///
/// ```rust,ignore
/// let data = vec![
///     ("I love this product".to_string(), "positive".to_string()),
///     ("This is terrible".to_string(), "negative".to_string()),
///     ("Great experience".to_string(), "positive".to_string()),
///     ("Awful quality".to_string(), "negative".to_string()),
/// ];
/// let classifier = MLTextClassifier::train(&data)?;
/// let predictions = classifier.predict("I love it")?;
/// // predictions: [("positive", 0.85), ("negative", 0.15)]
/// ```
pub struct MLTextClassifier {
    /// Vocabulary mapping token → feature index.
    vocab: HashMap<String, usize>,
    /// Ordered list of class labels (index matches logistic head class index).
    labels: Vec<String>,
    /// Trained logistic regression head.
    head: LogisticHead,
}

impl MLTextClassifier {
    /// Train a text classifier from `(text, label)` pairs.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::InsufficientData`] when fewer than 2 distinct labels
    /// are present in the training data.
    pub fn train(data: &[(String, String)]) -> Result<Self, PhiMlError> {
        // ── 1. Collect distinct labels ────────────────────────────────────────
        let mut label_set: Vec<String> = data
            .iter()
            .map(|(_, l)| l.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        label_set.sort(); // deterministic ordering

        if label_set.len() < 2 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLTextClassifier::train".into(),
                message: format!(
                    "at least 2 distinct labels are required, but only {} found",
                    label_set.len()
                ),
            });
        }

        let label_index: HashMap<String, usize> = label_set
            .iter()
            .enumerate()
            .map(|(i, l)| (l.clone(), i))
            .collect();

        // ── 2. Tokenise all documents ─────────────────────────────────────────
        let tokenised: Vec<Vec<String>> = data.iter().map(|(t, _)| tokenize(t)).collect();

        // ── 3. Build vocabulary ───────────────────────────────────────────────
        let vocab = build_vocabulary(tokenised.iter().map(|v| v.as_slice()));
        let vocab_size = vocab.len().max(1); // guard against empty corpus

        // ── 4. Build feature matrix and label vector ──────────────────────────
        let features: Vec<Vec<f32>> = tokenised
            .iter()
            .map(|tokens| bag_of_words(tokens, &vocab, vocab_size))
            .collect();

        let labels_idx: Vec<usize> = data
            .iter()
            .map(|(_, l)| *label_index.get(l).unwrap())
            .collect();

        // ── 5. Train logistic regression head ─────────────────────────────────
        let num_classes = label_set.len();
        let mut head = LogisticHead::new(num_classes, vocab_size);
        // 50 epochs, lr = 0.1 — lightweight but sufficient for the simple BoW model
        head.train(&features, &labels_idx, 50, 0.1);

        Ok(Self {
            vocab,
            labels: label_set,
            head,
        })
    }

    /// Predict class probabilities for `text`.
    ///
    /// Returns a list of `(label, confidence)` pairs sorted by descending confidence.
    ///
    /// # Errors
    ///
    /// This method is infallible for a trained model but returns `Result` for
    /// API consistency and future extensibility.
    pub fn predict(&self, text: &str) -> Result<Vec<(String, f32)>, PhiMlError> {
        let tokens = tokenize(text);
        let vocab_size = self.vocab.len().max(1);
        let features = bag_of_words(&tokens, &self.vocab, vocab_size);
        let proba = self.head.predict_proba(&features);

        let mut results: Vec<(String, f32)> = self
            .labels
            .iter()
            .zip(proba.iter())
            .map(|(label, &conf)| (label.clone(), conf))
            .collect();

        // Sort by descending confidence
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        Ok(results)
    }

    /// Returns the ordered list of class labels this model was trained on.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Returns the vocabulary size (number of unique tokens seen during training).
    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn sentiment_data() -> Vec<(String, String)> {
        vec![
            ("I love this product it is great".into(), "positive".into()),
            ("This is terrible awful bad".into(), "negative".into()),
            ("Great experience wonderful".into(), "positive".into()),
            ("Awful quality horrible".into(), "negative".into()),
            ("Amazing fantastic love it".into(), "positive".into()),
            ("Worst purchase ever hate it".into(), "negative".into()),
        ]
    }

    #[test]
    fn train_succeeds_with_two_labels() {
        let data = sentiment_data();
        let result = MLTextClassifier::train(&data);
        assert!(result.is_ok(), "training should succeed with 2 labels");
    }

    #[test]
    fn train_fails_with_single_label() {
        let data = vec![
            ("hello world".into(), "positive".into()),
            ("foo bar".into(), "positive".into()),
        ];
        let result = MLTextClassifier::train(&data);
        assert!(
            matches!(result, Err(PhiMlError::InsufficientData { .. })),
            "should return InsufficientData for single label"
        );
    }

    #[test]
    fn train_fails_with_empty_data() {
        let data: Vec<(String, String)> = vec![];
        let result = MLTextClassifier::train(&data);
        assert!(
            matches!(result, Err(PhiMlError::InsufficientData { .. })),
            "should return InsufficientData for empty data"
        );
    }

    #[test]
    fn predict_returns_all_labels() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        let predictions = classifier.predict("I love this").unwrap();
        assert_eq!(
            predictions.len(),
            2,
            "should return one entry per label"
        );
    }

    #[test]
    fn predict_confidences_sum_to_one() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        let predictions = classifier.predict("great product").unwrap();
        let total: f32 = predictions.iter().map(|(_, c)| c).sum();
        assert!(
            (total - 1.0).abs() < 1e-5,
            "confidences should sum to 1.0, got {total}"
        );
    }

    #[test]
    fn predict_sorted_descending() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        let predictions = classifier.predict("love amazing wonderful").unwrap();
        for window in predictions.windows(2) {
            assert!(
                window[0].1 >= window[1].1,
                "predictions should be sorted by descending confidence"
            );
        }
    }

    #[test]
    fn predict_positive_text_favours_positive_label() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        let predictions = classifier.predict("love amazing wonderful great").unwrap();
        assert_eq!(
            predictions[0].0, "positive",
            "strongly positive text should predict 'positive' first"
        );
    }

    #[test]
    fn predict_negative_text_favours_negative_label() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        let predictions = classifier.predict("terrible awful horrible worst").unwrap();
        assert_eq!(
            predictions[0].0, "negative",
            "strongly negative text should predict 'negative' first"
        );
    }

    #[test]
    fn predict_unknown_tokens_does_not_panic() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        // All tokens are OOV
        let result = classifier.predict("xyzzy quux blorb");
        assert!(result.is_ok(), "OOV tokens should not cause a panic or error");
    }

    #[test]
    fn labels_accessor_returns_sorted_labels() {
        let data = sentiment_data();
        let classifier = MLTextClassifier::train(&data).unwrap();
        let labels = classifier.labels();
        assert_eq!(labels, &["negative", "positive"]);
    }

    #[test]
    fn multi_class_train_and_predict() {
        let data = vec![
            ("football soccer goal".into(), "sports".into()),
            ("python rust programming code".into(), "tech".into()),
            ("recipe cook bake food".into(), "food".into()),
            ("goal kick match football".into(), "sports".into()),
            ("code compile debug rust".into(), "tech".into()),
            ("bake cake recipe oven".into(), "food".into()),
        ];
        let classifier = MLTextClassifier::train(&data).unwrap();
        let predictions = classifier.predict("football goal kick").unwrap();
        assert_eq!(predictions.len(), 3);
        assert_eq!(predictions[0].0, "sports");
    }
}
