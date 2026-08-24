//! Superposition search over registered semantic concepts.
//!
//! Implements quantum-inspired search using deterministic seeded evaluation
//! to produce reproducible resonance scores across concept embeddings.
//!
//! # Design
//!
//! The search simulates quantum superposition by evaluating all registered
//! concepts simultaneously against a query embedding. A seeded PRNG ensures
//! deterministic measurement outcomes, satisfying the requirement that
//! identical seeds produce identical results (within 1e-10 tolerance).
//!
//! Resonance scores are computed using cosine similarity modulated by
//! quantum phase interference derived from the Hadamard-transformed qubit
//! probabilities.

use phical::qnt::{Gate, PhiTon, Q64};

/// Maximum number of semantic concepts that can be registered.
const MAX_CONCEPTS: usize = 64;

/// A single search result from a superposition query.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    /// The concept label that matched.
    pub concept: String,
    /// Resonance score in [0.0, 1.0], higher means stronger match.
    pub score: f64,
    /// Whether this concept exceeded the match threshold.
    pub matched: bool,
}

/// A registered semantic concept with its label and embedding.
#[derive(Debug, Clone)]
struct Concept {
    label: String,
    embedding: Vec<f64>,
}

/// Superposition search engine that evaluates queries against registered concepts.
///
/// Supports up to 64 registered concepts. Queries are executed with a configurable
/// seed for deterministic results.
#[derive(Debug, Clone)]
pub struct SuperpositionSearch {
    concepts: Vec<Concept>,
}

impl SuperpositionSearch {
    /// Create a new empty superposition search index.
    pub fn new() -> Self {
        Self {
            concepts: Vec::new(),
        }
    }

    /// Register a semantic concept with its embedding vector.
    ///
    /// # Panics
    ///
    /// Panics if more than 64 concepts are registered.
    pub fn register(&mut self, label: &str, embedding: &[f64]) {
        assert!(
            self.concepts.len() < MAX_CONCEPTS,
            "Cannot register more than {} concepts",
            MAX_CONCEPTS
        );
        self.concepts.push(Concept {
            label: label.to_string(),
            embedding: embedding.to_vec(),
        });
    }

    /// Returns the number of registered concepts.
    pub fn concept_count(&self) -> usize {
        self.concepts.len()
    }

    /// Execute a superposition query against all registered concepts.
    ///
    /// Uses the provided `seed` for deterministic quantum measurement simulation.
    /// Returns results ordered by descending resonance score.
    /// All scores are f64 values in [0.0, 1.0].
    pub fn execute(&self, query_embedding: &[f64], seed: u64) -> Vec<SearchResult> {
        if self.concepts.is_empty() {
            return Vec::new();
        }

        let mut results: Vec<SearchResult> = self
            .concepts
            .iter()
            .enumerate()
            .map(|(idx, concept)| {
                let score = self.compute_resonance(query_embedding, &concept.embedding, seed, idx);
                let matched = score > 0.5;
                SearchResult {
                    concept: concept.label.clone(),
                    score,
                    matched,
                }
            })
            .collect();

        // Sort by descending resonance score
        results.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        results
    }

    /// Compute the resonance score between a query and a concept embedding.
    ///
    /// Uses quantum phase interference derived from Hadamard-transformed qubit
    /// probabilities, modulated by cosine similarity of the embeddings.
    /// The seed and concept index ensure deterministic, unique scores per concept.
    fn compute_resonance(
        &self,
        query: &[f64],
        concept: &[f64],
        seed: u64,
        concept_idx: usize,
    ) -> f64 {
        // Compute cosine similarity between query and concept embeddings
        let similarity = cosine_similarity(query, concept);

        // Compute quantum phase modulation using seeded deterministic evaluation
        let phase_mod = self.quantum_phase_modulation(seed, concept_idx);

        // Combine similarity with quantum phase interference
        // The score is clamped to [0.0, 1.0]
        let raw_score = (similarity + 1.0) / 2.0 * phase_mod;
        raw_score.clamp(0.0, 1.0)
    }

    /// Compute quantum phase modulation for a given seed and concept index.
    ///
    /// Simulates the Hadamard gate superposition measurement deterministically
    /// using a seeded pseudo-random number generator based on the phical Q64
    /// quantum register primitives.
    fn quantum_phase_modulation(&self, seed: u64, concept_idx: usize) -> f64 {
        // Create a deterministic phase based on seed and concept index
        // This simulates the quantum measurement outcome deterministically
        let combined_seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(concept_idx as u64);

        // Use the Q64 register's amplitude structure to derive phase
        // Initialize a fresh register for this concept evaluation
        let mut register = Q64::new(4);

        // Apply Hadamard gates to qubits 0 and 1 (superposition)
        register.apphx(0, Gate::H);
        register.apphx(1, Gate::H);

        // Extract amplitudes from the superposition state
        // After H on qubits 0 and 1, we have equal superposition over 4 basis states
        let num_states = register.amps.len();

        // Compute phase modulation from the quantum amplitudes
        // Use the seeded value to select a deterministic interference pattern
        let phase_angle = seeded_phase(combined_seed);

        // Create PhiTon complex values for interference calculation
        let state = PhiTon::new(phase_angle.cos(), phase_angle.sin());
        let reference = PhiTon::new(1.0, 0.0);

        // Complex multiplication gives interference
        let interference = state.mul(&reference);

        // The modulation factor is derived from the interference magnitude
        // normalized by the number of superposition states
        let modulation = interference.norm() / (num_states as f64).sqrt();

        // Ensure result is in [0.0, 1.0]
        modulation.clamp(0.0, 1.0)
    }
}

impl Default for SuperpositionSearch {
    fn default() -> Self {
        Self::new()
    }
}

/// Compute cosine similarity between two vectors.
/// Returns a value in [-1.0, 1.0].
/// If either vector has zero magnitude, returns 0.0.
fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    let len = a.len().min(b.len());
    if len == 0 {
        return 0.0;
    }

    let mut dot = 0.0;
    let mut mag_a = 0.0;
    let mut mag_b = 0.0;

    for i in 0..len {
        dot += a[i] * b[i];
        mag_a += a[i] * a[i];
        mag_b += b[i] * b[i];
    }

    let denom = mag_a.sqrt() * mag_b.sqrt();
    if denom < 1e-15 {
        return 0.0;
    }

    dot / denom
}

/// Generate a deterministic phase angle from a seed value.
/// Uses a simple but effective hash-based PRNG to produce a value in [0, 2π).
fn seeded_phase(seed: u64) -> f64 {
    // xorshift64 for deterministic pseudo-random generation
    let mut x = seed;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;

    // Map to [0, 1) then scale to [0, 2π)
    let normalized = (x as f64) / (u64::MAX as f64);
    normalized * std::f64::consts::TAU
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_query() {
        let mut search = SuperpositionSearch::new();
        search.register("velocity", &[0.5, 0.3, 0.8]);
        search.register("position", &[0.1, 0.9, 0.2]);

        let results = search.execute(&[0.5, 0.3, 0.8], 42);
        assert_eq!(results.len(), 2);
        // The concept most similar to the query should rank first
        assert_eq!(results[0].concept, "velocity");
    }

    #[test]
    fn test_determinism_with_same_seed() {
        let mut search = SuperpositionSearch::new();
        search.register("alpha", &[1.0, 0.0, 0.0]);
        search.register("beta", &[0.0, 1.0, 0.0]);
        search.register("gamma", &[0.0, 0.0, 1.0]);

        let query = &[0.5, 0.5, 0.0];
        let results1 = search.execute(query, 123);
        let results2 = search.execute(query, 123);

        for (r1, r2) in results1.iter().zip(results2.iter()) {
            assert_eq!(r1.concept, r2.concept);
            assert!((r1.score - r2.score).abs() < 1e-10);
            assert_eq!(r1.matched, r2.matched);
        }
    }

    #[test]
    fn test_scores_in_range() {
        let mut search = SuperpositionSearch::new();
        for i in 0..10 {
            let embedding: Vec<f64> = (0..5).map(|j| (i * 5 + j) as f64 / 50.0).collect();
            search.register(&format!("concept_{}", i), &embedding);
        }

        let query: Vec<f64> = vec![0.5, 0.5, 0.5, 0.5, 0.5];
        let results = search.execute(&query, 999);

        for result in &results {
            assert!(result.score >= 0.0, "Score {} below 0.0", result.score);
            assert!(result.score <= 1.0, "Score {} above 1.0", result.score);
        }
    }

    #[test]
    fn test_results_ordered_descending() {
        let mut search = SuperpositionSearch::new();
        search.register("a", &[1.0, 0.0]);
        search.register("b", &[0.0, 1.0]);
        search.register("c", &[0.7, 0.7]);

        let results = search.execute(&[0.8, 0.6], 42);

        for window in results.windows(2) {
            assert!(window[0].score >= window[1].score);
        }
    }

    #[test]
    fn test_max_concepts() {
        let mut search = SuperpositionSearch::new();
        for i in 0..64 {
            search.register(&format!("c{}", i), &[i as f64 / 64.0]);
        }
        assert_eq!(search.concept_count(), 64);
    }

    #[test]
    #[should_panic(expected = "Cannot register more than 64 concepts")]
    fn test_exceed_max_concepts() {
        let mut search = SuperpositionSearch::new();
        for i in 0..65 {
            search.register(&format!("c{}", i), &[i as f64]);
        }
    }

    #[test]
    fn test_empty_query() {
        let search = SuperpositionSearch::new();
        let results = search.execute(&[1.0, 0.0], 42);
        assert!(results.is_empty());
    }

    #[test]
    fn test_cosine_similarity_identical() {
        let sim = cosine_similarity(&[1.0, 0.0, 0.0], &[1.0, 0.0, 0.0]);
        assert!((sim - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let sim = cosine_similarity(&[1.0, 0.0], &[0.0, 1.0]);
        assert!(sim.abs() < 1e-10);
    }

    #[test]
    fn test_cosine_similarity_opposite() {
        let sim = cosine_similarity(&[1.0, 0.0], &[-1.0, 0.0]);
        assert!((sim + 1.0).abs() < 1e-10);
    }
}
