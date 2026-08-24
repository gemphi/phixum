//! Benchmarks module — transformer vs PhiFly resonance comparison.
//!
//! Provides structured benchmark types that compare FLOP counts between a standard
//! transformer attention layer (O(N²)) and the PhiFly resonance engine (O(N)),
//! demonstrating the scaling advantage of the resonance-based approach.

pub mod transformer_comparison;

pub use transformer_comparison::{
    BenchmarkResult, PhiFlyResonanceModel, TransformerModel, run_comparison_benchmark,
};
