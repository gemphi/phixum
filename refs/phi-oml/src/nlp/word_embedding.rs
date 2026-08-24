//! Word embedding lookup with nearest-neighbor queries and distance computation.
//!
//! `MLWordEmbedding` maps words to dense vector representations and supports
//! nearest-neighbor queries and cosine distance computation between word pairs.

use std::collections::HashMap;

use crate::error::PhiMlError;

// ─── Internal helpers ────────────────────────────────────────────────────────

/// Compute the cosine similarity between two vectors.
/// Returns a value in [-1.0, 1.0], or 0.0 if either vector has zero magnitude.
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    debug_assert_eq!(a.len(), b.len(), "vectors must have equal length");

    let dot: f32 = a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|&x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|&x| x * x).sum::<f32>().sqrt();

    if mag_a == 0.0 || mag_b == 0.0 {
        0.0
    } else {
        dot / (mag_a * mag_b)
    }
}

// ─── Public API ──────────────────────────────────────────────────────────────

/// A word embedding model that maps words to dense vector representations.
///
/// Supports vector lookup, nearest-neighbor queries (by cosine similarity),
/// and cosine distance computation between word pairs.
///
/// # Example
///
/// ```rust,ignore
/// use std::collections::HashMap;
///
/// let mut vocabulary = HashMap::new();
/// vocabulary.insert("king".to_string(), vec![0.5, 0.3, 0.1]);
/// vocabulary.insert("queen".to_string(), vec![0.4, 0.35, 0.15]);
/// vocabulary.insert("man".to_string(), vec![0.6, 0.1, 0.05]);
///
/// let embedding = MLWordEmbedding::new(vocabulary);
/// let vec = embedding.get_vector("king");
/// assert!(vec.is_some());
///
/// let neighbors = embedding.nearest_neighbors("king", 2).unwrap();
/// // Returns top-2 most similar words by cosine similarity
///
/// let dist = embedding.distance("king", "queen");
/// // Returns cosine distance (1 - cosine_similarity)
/// ```
#[derive(Debug)]
pub struct MLWordEmbedding {
    /// Mapping from word to its index in the vectors array.
    vocabulary: HashMap<String, usize>,
    /// Dense embedding vectors, one per vocabulary entry. Shape: [vocab_size][embedding_dim].
    vectors: Vec<Vec<f32>>,
    /// Reverse index: position → word (for nearest-neighbor results).
    index_to_word: Vec<String>,
}

impl MLWordEmbedding {
    /// Construct a new word embedding from a pre-built vocabulary mapping.
    ///
    /// Each entry maps a word to its dense vector representation.
    /// All vectors must have the same dimensionality.
    pub fn new(vocabulary: HashMap<String, Vec<f32>>) -> Self {
        let mut vocab_map: HashMap<String, usize> = HashMap::with_capacity(vocabulary.len());
        let mut vectors: Vec<Vec<f32>> = Vec::with_capacity(vocabulary.len());
        let mut index_to_word: Vec<String> = Vec::with_capacity(vocabulary.len());

        // Sort keys for deterministic ordering
        let mut entries: Vec<(String, Vec<f32>)> = vocabulary.into_iter().collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));

        for (idx, (word, vector)) in entries.into_iter().enumerate() {
            vocab_map.insert(word.clone(), idx);
            index_to_word.push(word);
            vectors.push(vector);
        }

        Self {
            vocabulary: vocab_map,
            vectors,
            index_to_word,
        }
    }

    /// Look up the embedding vector for a word.
    ///
    /// Returns `None` if the word is not in the vocabulary.
    pub fn get_vector(&self, word: &str) -> Option<&[f32]> {
        self.vocabulary
            .get(word)
            .map(|&idx| self.vectors[idx].as_slice())
    }

    /// Find the `count` nearest neighbors of a word by cosine similarity.
    ///
    /// Returns a list of `(word, similarity)` pairs sorted by descending similarity.
    /// The query word itself is excluded from results.
    ///
    /// # Errors
    ///
    /// Returns [`PhiMlError::MissingColumn`] if the word is not in the vocabulary.
    pub fn nearest_neighbors(
        &self,
        word: &str,
        count: usize,
    ) -> Result<Vec<(String, f32)>, PhiMlError> {
        let &query_idx = self.vocabulary.get(word).ok_or_else(|| PhiMlError::Config {
            operation: "MLWordEmbedding::nearest_neighbors".into(),
            message: format!("word '{}' not found in vocabulary", word),
        })?;

        let query_vec = &self.vectors[query_idx];

        // Compute cosine similarity with all other words
        let mut similarities: Vec<(usize, f32)> = self
            .vectors
            .iter()
            .enumerate()
            .filter(|(idx, _)| *idx != query_idx)
            .map(|(idx, vec)| (idx, cosine_similarity(query_vec, vec)))
            .collect();

        // Sort by descending similarity
        similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Take top-count results
        let results: Vec<(String, f32)> = similarities
            .into_iter()
            .take(count)
            .map(|(idx, sim)| (self.index_to_word[idx].clone(), sim))
            .collect();

        Ok(results)
    }

    /// Compute the cosine distance between two words.
    ///
    /// Cosine distance is defined as `1.0 - cosine_similarity(a, b)`.
    /// Returns `None` if either word is not in the vocabulary.
    ///
    /// This operation is symmetric: `distance(a, b) == distance(b, a)`.
    pub fn distance(&self, word_a: &str, word_b: &str) -> Option<f32> {
        let &idx_a = self.vocabulary.get(word_a)?;
        let &idx_b = self.vocabulary.get(word_b)?;

        let sim = cosine_similarity(&self.vectors[idx_a], &self.vectors[idx_b]);
        Some(1.0 - sim)
    }

    /// Returns the number of words in the vocabulary.
    pub fn vocab_size(&self) -> usize {
        self.vocabulary.len()
    }

    /// Returns the embedding dimensionality (length of each vector).
    /// Returns 0 if the vocabulary is empty.
    pub fn embedding_dim(&self) -> usize {
        self.vectors.first().map_or(0, |v| v.len())
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_embeddings() -> HashMap<String, Vec<f32>> {
        let mut vocab = HashMap::new();
        vocab.insert("king".to_string(), vec![0.5, 0.3, 0.1, 0.8]);
        vocab.insert("queen".to_string(), vec![0.45, 0.35, 0.12, 0.78]);
        vocab.insert("man".to_string(), vec![0.6, 0.1, 0.05, 0.4]);
        vocab.insert("woman".to_string(), vec![0.55, 0.15, 0.08, 0.42]);
        vocab.insert("dog".to_string(), vec![0.1, 0.8, 0.7, 0.05]);
        vocab.insert("cat".to_string(), vec![0.12, 0.75, 0.65, 0.08]);
        vocab
    }

    #[test]
    fn new_creates_embedding_from_vocabulary() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        assert_eq!(embedding.vocab_size(), 6);
        assert_eq!(embedding.embedding_dim(), 4);
    }

    #[test]
    fn get_vector_returns_correct_vector() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let vec = embedding.get_vector("king").unwrap();
        assert_eq!(vec, &[0.5, 0.3, 0.1, 0.8]);
    }

    #[test]
    fn get_vector_returns_none_for_unknown_word() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        assert!(embedding.get_vector("unknown").is_none());
    }

    #[test]
    fn nearest_neighbors_returns_correct_count() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let neighbors = embedding.nearest_neighbors("king", 3).unwrap();
        assert_eq!(neighbors.len(), 3);
    }

    #[test]
    fn nearest_neighbors_excludes_query_word() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let neighbors = embedding.nearest_neighbors("king", 5).unwrap();
        assert!(
            !neighbors.iter().any(|(w, _)| w == "king"),
            "query word should not appear in results"
        );
    }

    #[test]
    fn nearest_neighbors_sorted_descending() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let neighbors = embedding.nearest_neighbors("king", 5).unwrap();
        for window in neighbors.windows(2) {
            assert!(
                window[0].1 >= window[1].1,
                "neighbors should be sorted by descending similarity"
            );
        }
    }

    #[test]
    fn nearest_neighbors_error_for_unknown_word() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let result = embedding.nearest_neighbors("unknown", 3);
        assert!(result.is_err());
    }

    #[test]
    fn nearest_neighbors_king_closest_to_queen() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let neighbors = embedding.nearest_neighbors("king", 1).unwrap();
        assert_eq!(
            neighbors[0].0, "queen",
            "queen should be the nearest neighbor of king"
        );
    }

    #[test]
    fn distance_returns_value_for_known_words() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let dist = embedding.distance("king", "queen");
        assert!(dist.is_some());
        let d = dist.unwrap();
        assert!(d >= 0.0, "cosine distance should be non-negative for similar vectors");
    }

    #[test]
    fn distance_returns_none_for_unknown_word() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        assert!(embedding.distance("king", "unknown").is_none());
        assert!(embedding.distance("unknown", "king").is_none());
    }

    #[test]
    fn distance_is_symmetric() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let d_ab = embedding.distance("king", "queen").unwrap();
        let d_ba = embedding.distance("queen", "king").unwrap();
        assert!(
            (d_ab - d_ba).abs() < 1e-7,
            "distance should be symmetric: d(a,b) = d(b,a)"
        );
    }

    #[test]
    fn distance_same_word_is_zero() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let dist = embedding.distance("king", "king").unwrap();
        assert!(
            dist.abs() < 1e-6,
            "distance of a word to itself should be ~0, got {dist}"
        );
    }

    #[test]
    fn distance_dissimilar_words_is_larger() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        let d_king_queen = embedding.distance("king", "queen").unwrap();
        let d_king_dog = embedding.distance("king", "dog").unwrap();
        assert!(
            d_king_dog > d_king_queen,
            "king-dog distance should be larger than king-queen distance"
        );
    }

    #[test]
    fn empty_vocabulary() {
        let vocab: HashMap<String, Vec<f32>> = HashMap::new();
        let embedding = MLWordEmbedding::new(vocab);
        assert_eq!(embedding.vocab_size(), 0);
        assert_eq!(embedding.embedding_dim(), 0);
        assert!(embedding.get_vector("anything").is_none());
    }

    #[test]
    fn nearest_neighbors_count_exceeds_vocab() {
        let vocab = sample_embeddings();
        let embedding = MLWordEmbedding::new(vocab);
        // Request more neighbors than available (vocab - 1 = 5)
        let neighbors = embedding.nearest_neighbors("king", 100).unwrap();
        assert_eq!(neighbors.len(), 5, "should return at most vocab_size - 1 neighbors");
    }
}
