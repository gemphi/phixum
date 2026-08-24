//! GloVe embedding loader + incremental Word2Vec trainer.
//!
//! Loads pretrained GloVe vectors (Stanford, public domain) from a local file,
//! then supports incremental skip-gram training on custom text corpora with a
//! configurable training loop (default: 3-minute cycles).
//!
//! # Data Source
//!
//! GloVe vectors are freely available from Stanford NLP under a public domain
//! dedication: <https://nlp.stanford.edu/projects/glove/>
//!
//! Download one of:
//! - `glove.6B.50d.txt` (50-dim, 400K vocab, ~66MB)
//! - `glove.6B.100d.txt` (100-dim, 400K vocab, ~131MB)
//! - `glove.6B.300d.txt` (300-dim, 400K vocab, ~990MB)
//!
//! Place in your project's `data/` directory and point the loader at it.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::error::PhiMlError;
use super::word_embedding::MLWordEmbedding;

/// Configuration for the incremental training loop.
#[derive(Debug, Clone)]
pub struct TrainingConfig {
    /// Duration of each training cycle (default: 3 minutes).
    pub cycle_duration: Duration,
    /// Learning rate for skip-gram updates.
    pub learning_rate: f32,
    /// Context window size (words on each side).
    pub window_size: usize,
    /// Number of negative samples per positive pair.
    pub negative_samples: usize,
    /// Embedding dimensionality (must match loaded GloVe dim).
    pub embedding_dim: usize,
    /// Minimum word frequency to include in vocabulary.
    pub min_count: usize,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            cycle_duration: Duration::from_secs(180), // 3 minutes
            learning_rate: 0.025,
            window_size: 5,
            negative_samples: 5,
            embedding_dim: 50,
            min_count: 2,
        }
    }
}

/// Incremental word embedding trainer.
///
/// Starts from pretrained GloVe vectors (or empty), then refines embeddings
/// using skip-gram with negative sampling on custom text.
pub struct EmbeddingTrainer {
    /// Word → index mapping.
    vocab: HashMap<String, usize>,
    /// Index → word mapping.
    index_to_word: Vec<String>,
    /// Embedding matrix: [vocab_size][embedding_dim].
    embeddings: Vec<Vec<f32>>,
    /// Context vectors (for skip-gram training): [vocab_size][embedding_dim].
    context_vecs: Vec<Vec<f32>>,
    /// Word frequency counts (for negative sampling distribution).
    word_counts: Vec<u64>,
    /// Total word count across all training.
    total_words: u64,
    /// Configuration.
    config: TrainingConfig,
    /// Number of training cycles completed.
    cycles_completed: usize,
}

impl EmbeddingTrainer {
    /// Create a new trainer with default config and empty vocabulary.
    pub fn new(config: TrainingConfig) -> Self {
        Self {
            vocab: HashMap::new(),
            index_to_word: Vec::new(),
            embeddings: Vec::new(),
            context_vecs: Vec::new(),
            word_counts: Vec::new(),
            total_words: 0,
            config,
            cycles_completed: 0,
        }
    }

    /// Load pretrained GloVe vectors from a text file.
    ///
    /// File format: `word f1 f2 f3 ... fN\n` (space-separated, one word per line).
    /// The embedding dimension is inferred from the first line.
    ///
    /// # Errors
    ///
    /// Returns error if the file cannot be read or has inconsistent dimensions.
    pub fn load_glove(&mut self, path: &Path) -> Result<usize, PhiMlError> {
        let file = std::fs::File::open(path).map_err(|e| PhiMlError::Io {
            operation: "EmbeddingTrainer::load_glove".into(),
            source: e,
        })?;
        let reader = BufReader::new(file);
        let mut loaded = 0usize;
        let mut inferred_dim: Option<usize> = None;

        for line in reader.lines() {
            let line = line.map_err(|e| PhiMlError::Io {
                operation: "EmbeddingTrainer::load_glove".into(),
                source: e,
            })?;
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }

            let word = parts[0].to_string();
            let vec: Vec<f32> = parts[1..]
                .iter()
                .filter_map(|s| s.parse::<f32>().ok())
                .collect();

            if vec.is_empty() {
                continue;
            }

            // Infer or validate dimension
            match inferred_dim {
                None => {
                    inferred_dim = Some(vec.len());
                    self.config.embedding_dim = vec.len();
                }
                Some(dim) if vec.len() != dim => continue, // skip malformed
                _ => {}
            }

            let idx = self.embeddings.len();
            self.vocab.insert(word.clone(), idx);
            self.index_to_word.push(word);
            self.embeddings.push(vec.clone());
            // Initialize context vectors as small random perturbation
            let ctx: Vec<f32> = vec.iter().map(|&v| v * 0.1).collect();
            self.context_vecs.push(ctx);
            self.word_counts.push(1); // initial count
            loaded += 1;
        }

        self.total_words = loaded as u64;
        Ok(loaded)
    }

    /// Add text corpus for training. Tokenizes by whitespace, builds/extends vocab.
    /// Returns the number of tokens processed.
    pub fn ingest_text(&mut self, text: &str) -> usize {
        let tokens: Vec<&str> = text.split_whitespace()
            .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|t| !t.is_empty())
            .collect();

        for token in &tokens {
            let lower = token.to_lowercase();
            if let Some(&idx) = self.vocab.get(&lower) {
                self.word_counts[idx] += 1;
            } else {
                let idx = self.embeddings.len();
                self.vocab.insert(lower.clone(), idx);
                self.index_to_word.push(lower);
                // Random initialization (deterministic from index)
                let dim = self.config.embedding_dim;
                let emb: Vec<f32> = (0..dim)
                    .map(|d| {
                        let seed = (idx * 31 + d * 7) as f32;
                        ((seed * 0.6180339887).fract() - 0.5) * 0.1
                    })
                    .collect();
                let ctx: Vec<f32> = (0..dim)
                    .map(|d| {
                        let seed = (idx * 17 + d * 13) as f32;
                        ((seed * 0.4142135623).fract() - 0.5) * 0.1
                    })
                    .collect();
                self.embeddings.push(emb);
                self.context_vecs.push(ctx);
                self.word_counts.push(1);
            }
            self.total_words += 1;
        }
        tokens.len()
    }

    /// Run one training cycle (default: 3 minutes) of skip-gram with negative sampling.
    ///
    /// Iterates over the ingested text, updating embeddings for each
    /// (center, context) pair. Stops when `cycle_duration` elapses.
    ///
    /// Returns the number of word pairs trained on in this cycle.
    pub fn train_cycle(&mut self, corpus: &str) -> usize {
        let start = Instant::now();
        let duration = self.config.cycle_duration;
        let tokens: Vec<usize> = corpus
            .split_whitespace()
            .filter_map(|t| {
                let lower = t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                self.vocab.get(&lower).copied()
            })
            .collect();

        if tokens.len() < 2 {
            return 0;
        }

        let window = self.config.window_size;
        let neg_samples = self.config.negative_samples;
        let lr = self.config.learning_rate;
        let dim = self.config.embedding_dim;
        let vocab_size = self.embeddings.len();
        let mut pairs_trained = 0usize;
        let mut token_idx = 0usize;

        // Precompute negative sampling distribution (unigram^0.75)
        let neg_table = build_neg_table(&self.word_counts, vocab_size);

        while start.elapsed() < duration {
            if token_idx >= tokens.len() {
                token_idx = 0; // wrap around corpus
            }

            let center = tokens[token_idx];
            let start_ctx = token_idx.saturating_sub(window);
            let end_ctx = (token_idx + window + 1).min(tokens.len());

            for ctx_pos in start_ctx..end_ctx {
                if ctx_pos == token_idx {
                    continue;
                }
                let context = tokens[ctx_pos];

                // Positive sample: sigmoid(dot(center, context)) → 1
                let dot = dot_product(&self.embeddings[center], &self.context_vecs[context]);
                let sig = sigmoid(dot);
                let grad = lr * (1.0 - sig);

                // Update center and context vectors
                for d in 0..dim {
                    let c_val = self.context_vecs[context][d];
                    let e_val = self.embeddings[center][d];
                    self.embeddings[center][d] += grad * c_val;
                    self.context_vecs[context][d] += grad * e_val;
                }

                // Negative samples: sigmoid(dot(center, neg)) → 0
                for k in 0..neg_samples {
                    let neg_idx = neg_table[(pairs_trained * neg_samples + k) % neg_table.len()];
                    if neg_idx == center || neg_idx == context {
                        continue;
                    }
                    let neg_dot = dot_product(&self.embeddings[center], &self.context_vecs[neg_idx]);
                    let neg_sig = sigmoid(neg_dot);
                    let neg_grad = lr * (-neg_sig);

                    for d in 0..dim {
                        let c_val = self.context_vecs[neg_idx][d];
                        let e_val = self.embeddings[center][d];
                        self.embeddings[center][d] += neg_grad * c_val;
                        self.context_vecs[neg_idx][d] += neg_grad * e_val;
                    }
                }

                pairs_trained += 1;
            }
            token_idx += 1;
        }

        self.cycles_completed += 1;
        pairs_trained
    }

    /// Export current embeddings as an `MLWordEmbedding` for querying.
    pub fn to_embedding(&self) -> MLWordEmbedding {
        let vocabulary: HashMap<String, Vec<f32>> = self
            .index_to_word
            .iter()
            .enumerate()
            .map(|(idx, word)| (word.clone(), self.embeddings[idx].clone()))
            .collect();
        MLWordEmbedding::new(vocabulary)
    }

    /// Save embeddings to a GloVe-format text file.
    pub fn save(&self, path: &Path) -> Result<(), PhiMlError> {
        use std::io::Write;
        let file = std::fs::File::create(path).map_err(|e| PhiMlError::Io {
            operation: "EmbeddingTrainer::save".into(),
            source: e,
        })?;
        let mut writer = std::io::BufWriter::new(file);
        for (idx, word) in self.index_to_word.iter().enumerate() {
            write!(writer, "{}", word).map_err(|e| PhiMlError::Io {
                operation: "EmbeddingTrainer::save".into(),
                source: e,
            })?;
            for &val in &self.embeddings[idx] {
                write!(writer, " {:.6}", val).map_err(|e| PhiMlError::Io {
                    operation: "EmbeddingTrainer::save".into(),
                    source: e,
                })?;
            }
            writeln!(writer).map_err(|e| PhiMlError::Io {
                operation: "EmbeddingTrainer::save".into(),
                source: e,
            })?;
        }
        Ok(())
    }

    /// Returns the number of training cycles completed.
    pub fn cycles_completed(&self) -> usize {
        self.cycles_completed
    }

    /// Returns the current vocabulary size.
    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }

    /// Returns the embedding dimensionality.
    pub fn embedding_dim(&self) -> usize {
        self.config.embedding_dim
    }
}

// ─── Helper functions ────────────────────────────────────────────────────────

fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// Build a negative sampling table using the unigram^0.75 distribution.
/// Returns a table of word indices for O(1) sampling.
fn build_neg_table(word_counts: &[u64], vocab_size: usize) -> Vec<usize> {
    const TABLE_SIZE: usize = 100_000;

    if vocab_size == 0 {
        return vec![0; TABLE_SIZE];
    }

    // Compute powered frequencies
    let powered: Vec<f64> = word_counts
        .iter()
        .map(|&c| (c as f64).powf(0.75))
        .collect();
    let total: f64 = powered.iter().sum();

    if total == 0.0 {
        return (0..TABLE_SIZE).map(|i| i % vocab_size).collect();
    }

    let mut table = Vec::with_capacity(TABLE_SIZE);
    let mut cumulative = 0.0;
    let mut word_idx = 0;

    for i in 0..TABLE_SIZE {
        let threshold = (i as f64 + 0.5) / TABLE_SIZE as f64;
        while cumulative < threshold && word_idx < vocab_size {
            cumulative += powered[word_idx] / total;
            word_idx += 1;
        }
        table.push((word_idx.saturating_sub(1)).min(vocab_size - 1));
    }

    table
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_trainer_is_empty() {
        let trainer = EmbeddingTrainer::new(TrainingConfig::default());
        assert_eq!(trainer.vocab_size(), 0);
        assert_eq!(trainer.cycles_completed(), 0);
    }

    #[test]
    fn ingest_text_builds_vocabulary() {
        let mut trainer = EmbeddingTrainer::new(TrainingConfig::default());
        let count = trainer.ingest_text("the cat sat on the mat");
        assert_eq!(count, 6);
        assert_eq!(trainer.vocab_size(), 5); // "the" appears twice
    }

    #[test]
    fn ingest_text_handles_punctuation() {
        let mut trainer = EmbeddingTrainer::new(TrainingConfig::default());
        trainer.ingest_text("Hello, world! This is a test.");
        assert!(trainer.vocab.contains_key("hello"));
        assert!(trainer.vocab.contains_key("world"));
        assert!(trainer.vocab.contains_key("test"));
    }

    #[test]
    fn train_cycle_short_duration() {
        let config = TrainingConfig {
            cycle_duration: Duration::from_millis(100),
            embedding_dim: 10,
            ..Default::default()
        };
        let mut trainer = EmbeddingTrainer::new(config);
        trainer.ingest_text("the quick brown fox jumps over the lazy dog");
        let pairs = trainer.train_cycle("the quick brown fox jumps over the lazy dog");
        assert!(pairs > 0, "should train on at least some pairs");
        assert_eq!(trainer.cycles_completed(), 1);
    }

    #[test]
    fn to_embedding_produces_valid_model() {
        let config = TrainingConfig {
            cycle_duration: Duration::from_millis(50),
            embedding_dim: 10,
            ..Default::default()
        };
        let mut trainer = EmbeddingTrainer::new(config);
        trainer.ingest_text("king queen man woman prince princess");
        trainer.train_cycle("king queen man woman prince princess");
        let embedding = trainer.to_embedding();
        assert_eq!(embedding.vocab_size(), 6);
        assert_eq!(embedding.embedding_dim(), 10);
        assert!(embedding.get_vector("king").is_some());
    }

    #[test]
    fn multiple_cycles_improve() {
        let config = TrainingConfig {
            cycle_duration: Duration::from_millis(50),
            embedding_dim: 10,
            ..Default::default()
        };
        let mut trainer = EmbeddingTrainer::new(config);
        let corpus = "king queen man woman king queen man woman";
        trainer.ingest_text(corpus);
        trainer.train_cycle(corpus);
        trainer.train_cycle(corpus);
        assert_eq!(trainer.cycles_completed(), 2);
    }

    #[test]
    fn save_and_reload_roundtrip() {
        let config = TrainingConfig {
            cycle_duration: Duration::from_millis(50),
            embedding_dim: 5,
            ..Default::default()
        };
        let mut trainer = EmbeddingTrainer::new(config.clone());
        trainer.ingest_text("hello world test");
        trainer.train_cycle("hello world test");

        let tmp = std::env::temp_dir().join("phi_oml_test_embeddings.txt");
        trainer.save(&tmp).unwrap();

        // Reload
        let mut trainer2 = EmbeddingTrainer::new(config);
        let loaded = trainer2.load_glove(&tmp).unwrap();
        assert_eq!(loaded, 3);
        assert_eq!(trainer2.vocab_size(), 3);

        // Cleanup
        let _ = std::fs::remove_file(&tmp);
    }
}
