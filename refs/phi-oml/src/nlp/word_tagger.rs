//! Word tagging (sequence labeling) task model.
//!
//! `MLWordTagger` accepts sequences of `(token, tag)` pairs as training data and
//! learns a token→tag frequency table.  At prediction time it assigns the most
//! frequent tag for each known token and a default tag for unknown tokens.

use std::collections::HashMap;

use crate::error::PhiMlError;

// ─── Internal types ──────────────────────────────────────────────────────────

/// Per-token tag frequency counts.
type TagCounts = HashMap<String, usize>;

// ─── Public API ──────────────────────────────────────────────────────────────

/// A token-level sequence labeling model.
///
/// Internally uses a token→tag frequency table built from training data.
/// For each token in the input text, the model predicts the most frequently
/// observed tag for that token.  Unknown tokens receive the globally most
/// common tag.
///
/// # Example
///
/// ```rust,ignore
/// let data = vec![
///     vec![
///         ("John".to_string(), "B-PER".to_string()),
///         ("lives".to_string(), "O".to_string()),
///         ("in".to_string(), "O".to_string()),
///         ("London".to_string(), "B-LOC".to_string()),
///     ],
///     vec![
///         ("Alice".to_string(), "B-PER".to_string()),
///         ("works".to_string(), "O".to_string()),
///         ("at".to_string(), "O".to_string()),
///         ("Google".to_string(), "B-ORG".to_string()),
///     ],
/// ];
/// let tagger = MLWordTagger::train(&data)?;
/// let predictions = tagger.predict("John works in Paris")?;
/// // predictions: [("John", "B-PER", 1.0), ("works", "O", 1.0), ...]
/// ```
pub struct MLWordTagger {
    /// Token → (tag → count) frequency table.
    token_tag_counts: HashMap<String, TagCounts>,
    /// Global tag frequency counts (used for default tag selection).
    #[allow(dead_code)]
    global_tag_counts: TagCounts,
    /// The default tag assigned to unknown tokens (most frequent tag globally).
    default_tag: String,
    /// Ordered list of all distinct tags seen during training.
    tags: Vec<String>,
}

impl MLWordTagger {
    /// Train a word tagger from sequences of `(token, tag)` pairs.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::InsufficientData`] when fewer than 2 distinct tags
    /// are present in the training data.
    pub fn train(data: &[Vec<(String, String)>]) -> Result<Self, PhiMlError> {
        let mut token_tag_counts: HashMap<String, TagCounts> = HashMap::new();
        let mut global_tag_counts: TagCounts = HashMap::new();
        let mut tag_set: std::collections::HashSet<String> = std::collections::HashSet::new();

        for sequence in data {
            for (token, tag) in sequence {
                let lower_token = token.to_lowercase();
                *token_tag_counts
                    .entry(lower_token)
                    .or_default()
                    .entry(tag.clone())
                    .or_insert(0) += 1;
                *global_tag_counts.entry(tag.clone()).or_insert(0) += 1;
                tag_set.insert(tag.clone());
            }
        }

        if tag_set.len() < 2 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLWordTagger::train".into(),
                message: format!(
                    "at least 2 distinct tags are required, but only {} found",
                    tag_set.len()
                ),
            });
        }

        // Default tag = most frequent tag globally
        let default_tag = global_tag_counts
            .iter()
            .max_by_key(|(_, &count)| count)
            .map(|(tag, _)| tag.clone())
            .unwrap_or_default();

        let mut tags: Vec<String> = tag_set.into_iter().collect();
        tags.sort(); // deterministic ordering

        Ok(Self {
            token_tag_counts,
            global_tag_counts,
            default_tag,
            tags,
        })
    }

    /// Predict tags for each token in `text`.
    ///
    /// Returns a list of `(token, tag, confidence)` triples where:
    /// - `token` is the original whitespace-split token from the input
    /// - `tag` is the predicted tag
    /// - `confidence` is the proportion of training occurrences for that
    ///   token-tag pair (1.0 if the token was always seen with that tag)
    ///
    /// # Errors
    ///
    /// This method is infallible for a trained model but returns `Result` for
    /// API consistency and future extensibility.
    pub fn predict(&self, text: &str) -> Result<Vec<(String, String, f32)>, PhiMlError> {
        let tokens: Vec<&str> = text.split_ascii_whitespace().collect();
        let mut results = Vec::with_capacity(tokens.len());

        for token in tokens {
            let lower = token.to_lowercase();
            let (tag, confidence) = if let Some(tag_counts) = self.token_tag_counts.get(&lower) {
                // Find the most frequent tag for this token
                let total: usize = tag_counts.values().sum();
                let (best_tag, best_count) = tag_counts
                    .iter()
                    .max_by_key(|(_, &count)| count)
                    .map(|(t, &c)| (t.clone(), c))
                    .unwrap_or_else(|| (self.default_tag.clone(), 0));
                let conf = if total > 0 {
                    best_count as f32 / total as f32
                } else {
                    0.0
                };
                (best_tag, conf)
            } else {
                // Unknown token → default tag with low confidence
                (self.default_tag.clone(), 0.5)
            };

            results.push((token.to_string(), tag, confidence));
        }

        Ok(results)
    }

    /// Returns the default tag assigned to unknown tokens.
    pub fn default_tag(&self) -> &str {
        &self.default_tag
    }

    /// Returns the ordered list of all distinct tags seen during training.
    pub fn tags(&self) -> &[String] {
        &self.tags
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn ner_data() -> Vec<Vec<(String, String)>> {
        vec![
            vec![
                ("John".into(), "B-PER".into()),
                ("lives".into(), "O".into()),
                ("in".into(), "O".into()),
                ("London".into(), "B-LOC".into()),
            ],
            vec![
                ("Alice".into(), "B-PER".into()),
                ("works".into(), "O".into()),
                ("at".into(), "O".into()),
                ("Google".into(), "B-ORG".into()),
            ],
            vec![
                ("Bob".into(), "B-PER".into()),
                ("visited".into(), "O".into()),
                ("Paris".into(), "B-LOC".into()),
                ("and".into(), "O".into()),
                ("Berlin".into(), "B-LOC".into()),
            ],
        ]
    }

    #[test]
    fn train_succeeds_with_multiple_tags() {
        let data = ner_data();
        let result = MLWordTagger::train(&data);
        assert!(result.is_ok(), "training should succeed with multiple tags");
    }

    #[test]
    fn train_fails_with_single_tag() {
        let data = vec![vec![
            ("hello".into(), "O".into()),
            ("world".into(), "O".into()),
        ]];
        let result = MLWordTagger::train(&data);
        assert!(
            matches!(result, Err(PhiMlError::InsufficientData { .. })),
            "should return InsufficientData for single tag"
        );
    }

    #[test]
    fn train_fails_with_empty_data() {
        let data: Vec<Vec<(String, String)>> = vec![];
        let result = MLWordTagger::train(&data);
        assert!(
            matches!(result, Err(PhiMlError::InsufficientData { .. })),
            "should return InsufficientData for empty data"
        );
    }

    #[test]
    fn predict_returns_one_triple_per_token() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("John lives in London").unwrap();
        assert_eq!(predictions.len(), 4, "should return one triple per token");
    }

    #[test]
    fn predict_known_token_gets_correct_tag() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("John").unwrap();
        assert_eq!(predictions[0].0, "John");
        assert_eq!(predictions[0].1, "B-PER");
        assert!((predictions[0].2 - 1.0).abs() < 1e-5, "confidence should be 1.0");
    }

    #[test]
    fn predict_unknown_token_gets_default_tag() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("xyzzy").unwrap();
        assert_eq!(predictions[0].1, tagger.default_tag());
    }

    #[test]
    fn predict_confidence_in_valid_range() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("John lives in London xyzzy").unwrap();
        for (_, _, conf) in &predictions {
            assert!(
                *conf >= 0.0 && *conf <= 1.0,
                "confidence should be in [0, 1], got {conf}"
            );
        }
    }

    #[test]
    fn predict_preserves_original_token_casing() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("JOHN London").unwrap();
        assert_eq!(predictions[0].0, "JOHN", "should preserve original casing");
        assert_eq!(predictions[1].0, "London");
    }

    #[test]
    fn default_tag_is_most_frequent() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        // "O" appears most frequently in the training data
        assert_eq!(tagger.default_tag(), "O");
    }

    #[test]
    fn tags_accessor_returns_sorted_tags() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let tags = tagger.tags();
        let mut sorted = tags.to_vec();
        sorted.sort();
        assert_eq!(tags, &sorted, "tags should be sorted");
    }

    #[test]
    fn ambiguous_token_gets_most_frequent_tag() {
        // "bank" appears as both B-LOC and O, but more often as O
        let data = vec![
            vec![
                ("the".into(), "O".into()),
                ("bank".into(), "O".into()),
                ("is".into(), "O".into()),
                ("closed".into(), "O".into()),
            ],
            vec![
                ("the".into(), "O".into()),
                ("bank".into(), "O".into()),
                ("of".into(), "O".into()),
                ("england".into(), "B-ORG".into()),
            ],
            vec![
                ("river".into(), "O".into()),
                ("bank".into(), "B-LOC".into()),
            ],
        ];
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("bank").unwrap();
        // "bank" → O (2 times) vs B-LOC (1 time)
        assert_eq!(predictions[0].1, "O");
        // Confidence = 2/3
        assert!((predictions[0].2 - 2.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn predict_empty_text_returns_empty() {
        let data = ner_data();
        let tagger = MLWordTagger::train(&data).unwrap();
        let predictions = tagger.predict("").unwrap();
        assert!(predictions.is_empty());
    }
}
