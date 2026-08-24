//! Transformer vs PhiFly resonance model comparison benchmarks.
//!
//! Implements structured benchmark types that compute and compare FLOP counts
//! for a standard transformer attention layer (O(N²)) against the PhiFly
//! resonance engine (O(N)), demonstrating the scaling advantage of the
//! resonance-based approach.

use crate::phifly::aoc::AOCSignal;
use crate::phifly::resonance::{cpu_resonance, CpuResonanceEngine};
use glam::Vec2;

// ─── TransformerModel ───────────────────────────────────────────────────────

/// A simplified transformer attention model for FLOP comparison.
///
/// Models the computational cost of a standard multi-head self-attention layer
/// with quadratic complexity O(N² * d_model).
#[derive(Debug, Clone)]
pub struct TransformerModel {
    /// Model embedding dimension.
    pub d_model: usize,
    /// Number of attention heads.
    pub num_heads: usize,
}

impl TransformerModel {
    /// Create a new TransformerModel with the given embedding dimension and head count.
    pub fn new(d_model: usize, num_heads: usize) -> Self {
        Self { d_model, num_heads }
    }

    /// Simulate a forward pass over the given token count.
    ///
    /// Returns a tuple of (dummy attention output, flop count).
    /// The output is a Vec of Vec<f32> representing per-token embeddings (zeros).
    pub fn forward(&self, tokens: usize) -> (Vec<Vec<f32>>, u64) {
        // Produce dummy output: one d_model-sized vector per token
        let output = vec![vec![0.0f32; self.d_model]; tokens];
        let flops = self.flops(tokens);
        (output, flops)
    }

    /// Compute the number of floating-point operations for N tokens.
    ///
    /// Formula: `2 * N² * d_model`
    ///
    /// This accounts for the QK^T matmul (N² * d_model) and the attention-weighted
    /// value projection (N² * d_model).
    pub fn flops(&self, n_tokens: usize) -> u64 {
        2 * (n_tokens as u64) * (n_tokens as u64) * (self.d_model as u64)
    }
}

// ─── PhiFlyResonanceModel ───────────────────────────────────────────────────

/// PhiFly resonance model wrapper for benchmark comparison.
///
/// Wraps a [`CpuResonanceEngine`] and computes FLOP counts for the O(N) linear
/// resonance computation path.
#[derive(Debug, Clone)]
pub struct PhiFlyResonanceModel {
    /// The underlying CPU resonance engine.
    pub engine: CpuResonanceEngine,
}

impl PhiFlyResonanceModel {
    /// Create a new PhiFlyResonanceModel with the given temporal decay factor.
    pub fn new(temporal_decay: f32) -> Self {
        Self {
            engine: CpuResonanceEngine::new(temporal_decay),
        }
    }

    /// Simulate a forward pass over the given signals with a jitter vector.
    ///
    /// Returns a tuple of (resonance values per signal, flop count).
    /// Each signal is processed through the CpuResonanceEngine's resonate method.
    pub fn forward(&self, signals: &[AOCSignal], jitter: Vec2) -> (Vec<f32>, u64) {
        let results: Vec<f32> = signals.iter().map(|s| cpu_resonance(s, jitter)).collect();
        let flops = self.flops(signals.len());
        (results, flops)
    }

    /// Compute the number of floating-point operations for N signals.
    ///
    /// Formula: `8 * N`
    ///
    /// Each signal requires 8 FLOPs:
    /// - 4 multiplies + 2 add/sub for complex multiplication
    /// - 1 atan2 for phase extraction
    /// - 1 misc (load/store)
    pub fn flops(&self, n_signals: usize) -> u64 {
        8 * (n_signals as u64)
    }
}

// ─── BenchmarkResult ────────────────────────────────────────────────────────

/// Result of a single comparison benchmark at a specific token/signal count.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchmarkResult {
    /// Number of tokens/signals processed.
    pub token_count: usize,
    /// FLOP count for the transformer model at this token count.
    pub transformer_flops: u64,
    /// FLOP count for the PhiFly resonance model at this signal count.
    pub resonance_flops: u64,
    /// Speedup ratio: transformer_flops / resonance_flops.
    pub speedup_ratio: f64,
}

// ─── run_comparison_benchmark ───────────────────────────────────────────────

/// Run a comparison benchmark at standard token counts [64, 256, 1024, 4096].
///
/// Creates a TransformerModel (d_model=128, num_heads=8) and a PhiFlyResonanceModel
/// (temporal_decay=0.95), then computes FLOP counts and speedup ratios at each
/// token count.
///
/// # Returns
///
/// A vector of 4 [`BenchmarkResult`] entries, one per token count, with
/// monotonically increasing speedup ratios demonstrating the O(N) vs O(N²) advantage.
pub fn run_comparison_benchmark() -> Vec<BenchmarkResult> {
    let token_counts = [64, 256, 1024, 4096];
    let transformer = TransformerModel::new(128, 8);
    let phifly = PhiFlyResonanceModel::new(0.95);

    token_counts
        .iter()
        .map(|&n| {
            let transformer_flops = transformer.flops(n);
            let resonance_flops = phifly.flops(n);
            let speedup_ratio = transformer_flops as f64 / resonance_flops as f64;

            BenchmarkResult {
                token_count: n,
                transformer_flops,
                resonance_flops,
                speedup_ratio,
            }
        })
        .collect()
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transformer_model_new() {
        let model = TransformerModel::new(128, 8);
        assert_eq!(model.d_model, 128);
        assert_eq!(model.num_heads, 8);
    }

    #[test]
    fn test_transformer_flops_formula() {
        let model = TransformerModel::new(128, 8);
        // 2 * N² * d_model
        assert_eq!(model.flops(64), 2 * 64 * 64 * 128);
        assert_eq!(model.flops(256), 2 * 256 * 256 * 128);
        assert_eq!(model.flops(1024), 2 * 1024 * 1024 * 128);
        assert_eq!(model.flops(4096), 2 * 4096 * 4096 * 128);
    }

    #[test]
    fn test_transformer_forward_returns_output_and_flops() {
        let model = TransformerModel::new(128, 8);
        let (output, flops) = model.forward(64);
        assert_eq!(output.len(), 64);
        assert_eq!(output[0].len(), 128);
        assert_eq!(flops, model.flops(64));
    }

    #[test]
    fn test_phifly_model_new() {
        let model = PhiFlyResonanceModel::new(0.9);
        assert_eq!(model.engine.temporal_decay, 0.9);
    }

    #[test]
    fn test_phifly_flops_formula() {
        let model = PhiFlyResonanceModel::new(0.95);
        // 8 * N
        assert_eq!(model.flops(64), 8 * 64);
        assert_eq!(model.flops(256), 8 * 256);
        assert_eq!(model.flops(1024), 8 * 1024);
        assert_eq!(model.flops(4096), 8 * 4096);
    }

    #[test]
    fn test_phifly_forward_returns_results_and_flops() {
        let model = PhiFlyResonanceModel::new(0.95);
        let signals: Vec<AOCSignal> = (0..64)
            .map(|i| AOCSignal::new(i as f32 * 0.1, 1.0))
            .collect();
        let jitter = Vec2::new(1.0, 0.0);
        let (results, flops) = model.forward(&signals, jitter);
        assert_eq!(results.len(), 64);
        assert_eq!(flops, model.flops(64));
    }

    #[test]
    fn test_phifly_forward_resonance_values_correct() {
        let model = PhiFlyResonanceModel::new(0.95);
        let signals = vec![
            AOCSignal::new(0.0, 1.0),
            AOCSignal::new(std::f32::consts::FRAC_PI_2, 1.0),
        ];
        let jitter = Vec2::new(1.0, 0.0);
        let (results, _) = model.forward(&signals, jitter);
        // Signal at phase 0, amp 1 with jitter (1,0): complex (1,0)*(1,0) = (1,0), atan2(0,1) = 0
        assert!(results[0].abs() < 1e-6);
        // Signal at phase PI/2, amp 1 with jitter (1,0): complex (0,1)*(1,0) = (0,1), atan2(1,0) = PI/2
        assert!((results[1] - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn test_benchmark_result_fields() {
        let result = BenchmarkResult {
            token_count: 256,
            transformer_flops: 2 * 256 * 256 * 128,
            resonance_flops: 8 * 256,
            speedup_ratio: (2 * 256 * 256 * 128) as f64 / (8 * 256) as f64,
        };
        assert_eq!(result.token_count, 256);
        assert_eq!(result.transformer_flops, 16_777_216);
        assert_eq!(result.resonance_flops, 2048);
        assert!((result.speedup_ratio - 8192.0).abs() < 1e-6);
    }

    #[test]
    fn test_run_comparison_benchmark_produces_four_results() {
        let results = run_comparison_benchmark();
        assert_eq!(results.len(), 4);
    }

    #[test]
    fn test_run_comparison_benchmark_token_counts() {
        let results = run_comparison_benchmark();
        let counts: Vec<usize> = results.iter().map(|r| r.token_count).collect();
        assert_eq!(counts, vec![64, 256, 1024, 4096]);
    }

    #[test]
    fn test_run_comparison_benchmark_increasing_speedup() {
        let results = run_comparison_benchmark();
        // Speedup ratio should increase with token count (O(N²) vs O(N))
        for i in 1..results.len() {
            assert!(
                results[i].speedup_ratio > results[i - 1].speedup_ratio,
                "Speedup at N={} ({}) should exceed N={} ({})",
                results[i].token_count,
                results[i].speedup_ratio,
                results[i - 1].token_count,
                results[i - 1].speedup_ratio,
            );
        }
    }

    #[test]
    fn test_run_comparison_benchmark_resonance_always_cheaper() {
        let results = run_comparison_benchmark();
        for result in &results {
            assert!(
                result.resonance_flops < result.transformer_flops,
                "Resonance ({}) should be cheaper than Transformer ({}) at N={}",
                result.resonance_flops,
                result.transformer_flops,
                result.token_count,
            );
        }
    }

    #[test]
    fn test_speedup_ratio_correctness() {
        let results = run_comparison_benchmark();
        for result in &results {
            let expected = result.transformer_flops as f64 / result.resonance_flops as f64;
            assert!(
                (result.speedup_ratio - expected).abs() < 1e-10,
                "Speedup ratio mismatch at N={}",
                result.token_count,
            );
        }
    }
}
