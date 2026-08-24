//! Natural Language Processing task models.
//!
//! This module provides:
//! - `MLTextClassifier` — text document classification (sentiment, topic)
//! - `MLWordTagger` — token-level sequence labeling (NER, POS tagging)
//! - `MLWordEmbedding` — word vector lookup with nearest-neighbor queries
//! - `MLGazetteer` — dictionary-based entity recognition with Aho-Corasick matching
//! - `EmbeddingTrainer` — GloVe loader + incremental Word2Vec training (3-min cycles)

pub mod text_classifier;
pub mod word_tagger;
pub mod word_embedding;
pub mod gazetteer;
pub mod glove_trainer;

pub use text_classifier::MLTextClassifier;
pub use word_tagger::MLWordTagger;
pub use word_embedding::MLWordEmbedding;
pub use gazetteer::MLGazetteer;
pub use glove_trainer::{EmbeddingTrainer, TrainingConfig};
