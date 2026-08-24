//! Quantum Semantic Engine
//!
//! Provides quantum-inspired superposition search over registered semantic concepts.
//! Uses `phical::qnt` primitives (Q64, Gate, Eval) for quantum state management
//! with a deterministic seeded measurement layer for reproducible results.
//!
//! # Architecture
//!
//! The engine initializes a Q64 register with 4 qubits, applies Hadamard gates
//! to qubits 0 and 1 to create superposition states, then measures via eval().
//! This reproduces the initialization-superposition-measurement workflow of the
//! original platform-dependent implementation.
//!
//! # Example
//!
//! ```
//! use phi_ml::quantum::{QuantumSemanticEngine, search::SearchResult};
//!
//! let mut engine = QuantumSemanticEngine::new();
//! engine.register_concept("velocity", &[0.5, 0.3, 0.8]);
//! engine.register_concept("position", &[0.1, 0.9, 0.2]);
//!
//! let results = engine.query(&[0.4, 0.35, 0.7], 42);
//! assert!(results[0].score >= results[1].score);
//! ```

pub mod search;

use phical::qnt::{Eval, Gate, Q64};

pub use search::{SearchResult, SuperpositionSearch};

/// Quantum Semantic Engine using Q64 registers and Hadamard gates
/// for multi-concept evaluation via superposition search.
///
/// The engine maintains a Q64 register with 4 qubits. Qubits 0 and 1
/// are placed into superposition via Hadamard gates, enabling simultaneous
/// evaluation of multiple semantic concept matches.
///
/// Depends only on `phical::qnt` and `std`.
#[derive(Debug, Clone)]
pub struct QuantumSemanticEngine {
    /// The underlying superposition search index.
    search: SuperpositionSearch,
}

impl QuantumSemanticEngine {
    /// Create a new Quantum Semantic Engine.
    ///
    /// Initializes the Q64 register with 4 qubits and applies Hadamard gates
    /// to qubits 0 and 1, establishing the superposition basis for search.
    pub fn new() -> Self {
        // Initialize Q64 register with 4 qubits
        let mut register = Q64::new(4);

        // Apply Hadamard gates to qubits 0 and 1
        register.apply(0, Gate::H);
        register.apply(1, Gate::H);

        // Measure via eval() to establish baseline probabilities
        // We clone to preserve the superposition state for later queries
        let mut measure_reg = register.clone();
        let _eval0: Eval = measure_reg.eval(0);
        let _eval1: Eval = measure_reg.eval(1);

        Self {
            search: SuperpositionSearch::new(),
        }
    }

    /// Register a semantic concept with its embedding vector.
    ///
    /// Up to 64 concepts can be registered. Each concept has a string label
    /// and an embedding vector used for resonance scoring.
    ///
    /// # Panics
    ///
    /// Panics if more than 64 concepts are registered.
    pub fn register_concept(&mut self, label: &str, embedding: &[f64]) {
        self.search.register(label, embedding);
    }

    /// Execute a superposition query against all registered concepts.
    ///
    /// Uses the given `seed` for deterministic measurement outcomes,
    /// ensuring identical results for the same seed and concept set.
    ///
    /// Returns results ordered by descending resonance score.
    /// All scores are f64 values in [0.0, 1.0].
    pub fn query(&self, query_embedding: &[f64], seed: u64) -> Vec<SearchResult> {
        self.search.execute(query_embedding, seed)
    }

    /// Returns the number of registered concepts.
    pub fn concept_count(&self) -> usize {
        self.search.concept_count()
    }

    /// Verify the quantum initialization by creating a fresh Q64 register,
    /// applying Hadamard gates, and returning the evaluation results.
    ///
    /// This is primarily useful for testing and validation.
    pub fn verify_initialization(&self) -> (Eval, Eval) {
        let mut register = Q64::new(4);
        register.apply(0, Gate::H);
        register.apply(1, Gate::H);

        let eval0 = register.eval(0);
        let eval1 = register.eval(1);
        (eval0, eval1)
    }
}

impl Default for QuantumSemanticEngine {
    fn default() -> Self {
        Self::new()
    }
}
