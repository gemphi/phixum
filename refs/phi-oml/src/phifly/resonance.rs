//! CPU resonance computation path, complexity models, and ResonanceEngine trait.
//!
//! Provides the CPU fallback for resonance computation when GPU is unavailable,
//! defines complexity models for comparing PhiFly O(N) with Transformer O(N²),
//! and exposes the [`ResonanceEngine`] trait for pluggable resonance backends.

use glam::Vec2;

use super::aoc::AOCSignal;

// ─── ResonanceEngine Trait ──────────────────────────────────────────────────

/// Trait abstracting resonance computation for pluggable backends (CPU, GPU, custom).
pub trait ResonanceEngine {
    /// Compute resonance from a point velocity and jitter signal.
    ///
    /// Uses complex multiplication of the two Vec2 inputs and returns the
    /// phase angle (atan2) of the result.
    fn resonate(&self, point_velocity: Vec2, jitter_signal: Vec2) -> f32;

    /// Fuse multiple resonance states into a single value.
    ///
    /// Returns 0.0 for an empty slice. For non-empty slices, computes a
    /// weighted temporal average using exponential decay.
    fn fuse_resonance(&self, states: &[f32]) -> f32;
}

// ─── CpuResonanceEngine ─────────────────────────────────────────────────────

/// CPU-based resonance engine using complex multiplication.
///
/// Implements [`ResonanceEngine`] with a configurable temporal decay factor
/// used for fusing multiple resonance states via weighted averaging.
#[derive(Debug, Clone)]
pub struct CpuResonanceEngine {
    /// Temporal decay factor for exponential weighting in `fuse_resonance`.
    /// Values closer to 1.0 weight recent states more equally;
    /// values closer to 0.0 heavily favor the most recent state.
    pub temporal_decay: f32,
}

impl CpuResonanceEngine {
    /// Create a new CpuResonanceEngine with the given temporal decay factor.
    pub fn new(temporal_decay: f32) -> Self {
        Self { temporal_decay }
    }
}

impl Default for CpuResonanceEngine {
    fn default() -> Self {
        Self {
            temporal_decay: 0.95,
        }
    }
}

impl ResonanceEngine for CpuResonanceEngine {
    fn resonate(&self, point_velocity: Vec2, jitter_signal: Vec2) -> f32 {
        // Complex multiplication: (a+bi)(c+di) = (ac-bd) + (ad+bc)i
        let a = point_velocity.x;
        let b = point_velocity.y;
        let c = jitter_signal.x;
        let d = jitter_signal.y;

        let re = a * c - b * d;
        let im = a * d + b * c;

        // atan2(0, 0) returns 0.0 in Rust, handling zero-magnitude inputs
        im.atan2(re)
    }

    fn fuse_resonance(&self, states: &[f32]) -> f32 {
        if states.is_empty() {
            return 0.0;
        }

        // Weighted temporal average with exponential decay
        let mut sum = 0.0f32;
        let mut weight_sum = 0.0f32;

        for (i, &state) in states.iter().enumerate() {
            let weight = self.temporal_decay.powi(i as i32);
            sum += state * weight;
            weight_sum += weight;
        }

        if weight_sum > 0.0 {
            sum / weight_sum
        } else {
            0.0
        }
    }
}

/// Compute resonance for a single signal on the CPU path.
///
/// Algorithm:
/// 1. Convert signal phase+amplitude to complex: (amp * cos(phase), amp * sin(phase))
/// 2. Convert jitter to complex: (jitter.x, jitter.y)
/// 3. Complex multiply: (a.re*b.re - a.im*b.im, a.re*b.im + a.im*b.re)
/// 4. Output phase: atan2(result.im, result.re)
pub fn cpu_resonance(signal: &AOCSignal, jitter: Vec2) -> f32 {
    // Step 1: signal to complex
    let sig_re = signal.amplitude * signal.phase.cos();
    let sig_im = signal.amplitude * signal.phase.sin();

    // Step 2: jitter as complex
    let jit_re = jitter.x;
    let jit_im = jitter.y;

    // Step 3: complex multiply
    let res_re = sig_re * jit_re - sig_im * jit_im;
    let res_im = sig_re * jit_im + sig_im * jit_re;

    // Step 4: output phase
    res_im.atan2(res_re)
}

/// Compute resonance for a batch of signals on the CPU path.
///
/// Returns a vector of output phases, one per input signal.
pub fn cpu_resonance_batch(signals: &[AOCSignal], jitter: Vec2) -> Vec<f32> {
    signals.iter().map(|s| cpu_resonance(s, jitter)).collect()
}

/// PhiFly resonance model — O(N) complexity.
///
/// Each signal requires 12 floating-point operations:
/// - 2 trig ops (cos, sin) for signal-to-complex
/// - 4 multiplies + 2 subtracts/adds for complex multiply
/// - 1 atan2 for output phase
/// - 3 misc (loads/stores counted as flops for comparison)
pub struct PhiFlyResonanceModel;

impl PhiFlyResonanceModel {
    /// Calculate the number of floating-point operations for N signals.
    ///
    /// Returns N * 12 (O(N) linear complexity).
    pub fn flop_count(n: usize) -> usize {
        n * 12
    }
}

/// Transformer model reference — O(N²) complexity.
///
/// For comparison: a standard transformer attention layer with embedding
/// dimension 128 requires N*N*128 (QK^T) + N*N*3 (softmax+output) = N*N*131 flops.
pub struct TransformerModel;

impl TransformerModel {
    /// Calculate the number of floating-point operations for N tokens.
    ///
    /// Returns N * N * 131 (O(N²) quadratic complexity).
    pub fn flop_count(n: usize) -> usize {
        n * n * 131
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_resonance_identity_jitter() {
        // Jitter (1, 0) acts as identity for the real component
        let signal = AOCSignal::new(0.0, 1.0);
        let jitter = Vec2::new(1.0, 0.0);
        let result = cpu_resonance(&signal, jitter);
        // signal complex = (1, 0), jitter = (1, 0), product = (1, 0), atan2(0, 1) = 0
        assert!(result.abs() < 1e-6);
    }

    #[test]
    fn test_cpu_resonance_90_degree_jitter() {
        // Signal at phase 0, amplitude 1 → complex (1, 0)
        // Jitter (0, 1) → complex multiply: (0*1 - 0*0, 1*1 + 0*0) = (0, 1)
        // atan2(1, 0) = PI/2
        let signal = AOCSignal::new(0.0, 1.0);
        let jitter = Vec2::new(0.0, 1.0);
        let result = cpu_resonance(&signal, jitter);
        assert!((result - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn test_phifly_flop_count() {
        assert_eq!(PhiFlyResonanceModel::flop_count(1), 12);
        assert_eq!(PhiFlyResonanceModel::flop_count(64), 768);
        assert_eq!(PhiFlyResonanceModel::flop_count(256), 3072);
    }

    #[test]
    fn test_transformer_flop_count() {
        assert_eq!(TransformerModel::flop_count(1), 131);
        assert_eq!(TransformerModel::flop_count(64), 64 * 64 * 131);
    }

    #[test]
    fn test_phifly_cheaper_than_transformer_above_64() {
        // For N > 64, PhiFly should be cheaper
        for n in [65, 128, 256, 512, 1024, 4096] {
            let phifly = PhiFlyResonanceModel::flop_count(n);
            let transformer = TransformerModel::flop_count(n);
            assert!(
                phifly < transformer,
                "PhiFly ({}) should be cheaper than Transformer ({}) at N={}",
                phifly,
                transformer,
                n
            );
        }
    }

    #[test]
    fn test_cpu_resonance_batch() {
        let signals = vec![
            AOCSignal::new(0.0, 1.0),
            AOCSignal::new(std::f32::consts::FRAC_PI_2, 1.0),
        ];
        let jitter = Vec2::new(1.0, 0.0);
        let results = cpu_resonance_batch(&signals, jitter);
        assert_eq!(results.len(), 2);
        assert!(results[0].abs() < 1e-6);
        assert!((results[1] - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    // ─── ResonanceEngine / CpuResonanceEngine tests ─────────────────────────

    #[test]
    fn test_cpu_resonance_engine_default() {
        let engine = CpuResonanceEngine::default();
        assert_eq!(engine.temporal_decay, 0.95);
    }

    #[test]
    fn test_cpu_resonance_engine_new() {
        let engine = CpuResonanceEngine::new(0.8);
        assert_eq!(engine.temporal_decay, 0.8);
    }

    #[test]
    fn test_resonate_zero_inputs_returns_zero() {
        let engine = CpuResonanceEngine::new(0.9);
        let result = engine.resonate(Vec2::ZERO, Vec2::ZERO);
        assert_eq!(result, 0.0);
    }

    #[test]
    fn test_resonate_complex_multiplication() {
        let engine = CpuResonanceEngine::new(0.9);
        // (1+0i) * (0+1i) = (0+1i), atan2(1, 0) = PI/2
        let result = engine.resonate(Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0));
        assert!((result - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn test_resonate_identity() {
        let engine = CpuResonanceEngine::new(0.9);
        // (1+0i) * (1+0i) = (1+0i), atan2(0, 1) = 0
        let result = engine.resonate(Vec2::new(1.0, 0.0), Vec2::new(1.0, 0.0));
        assert!(result.abs() < 1e-6);
    }

    #[test]
    fn test_resonate_negative_result() {
        let engine = CpuResonanceEngine::new(0.9);
        // (1+0i) * (0-1i) = (0-1i), atan2(-1, 0) = -PI/2
        let result = engine.resonate(Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0));
        assert!((result + std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn test_fuse_resonance_empty_returns_zero() {
        let engine = CpuResonanceEngine::new(0.9);
        let result = engine.fuse_resonance(&[]);
        assert_eq!(result, 0.0);
    }

    #[test]
    fn test_fuse_resonance_single_value() {
        let engine = CpuResonanceEngine::new(0.9);
        // Single value: weight = decay^0 = 1.0, so result = value
        let result = engine.fuse_resonance(&[0.5]);
        assert!((result - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_fuse_resonance_weighted_average() {
        let engine = CpuResonanceEngine::new(0.5);
        // states = [1.0, 1.0]
        // weights = [0.5^0, 0.5^1] = [1.0, 0.5]
        // sum = 1.0*1.0 + 1.0*0.5 = 1.5
        // weight_sum = 1.0 + 0.5 = 1.5
        // result = 1.5 / 1.5 = 1.0
        let result = engine.fuse_resonance(&[1.0, 1.0]);
        assert!((result - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_fuse_resonance_decay_weighting() {
        let engine = CpuResonanceEngine::new(0.5);
        // states = [2.0, 0.0]
        // weights = [1.0, 0.5]
        // sum = 2.0*1.0 + 0.0*0.5 = 2.0
        // weight_sum = 1.5
        // result = 2.0 / 1.5 ≈ 1.333
        let result = engine.fuse_resonance(&[2.0, 0.0]);
        assert!((result - 2.0 / 1.5).abs() < 1e-6);
    }

    #[test]
    fn test_fuse_resonance_zero_decay() {
        // With temporal_decay = 0.0, only the first element has weight (0^0 = 1)
        // All subsequent weights are 0^i = 0 for i > 0
        let engine = CpuResonanceEngine::new(0.0);
        let result = engine.fuse_resonance(&[3.0, 1.0, 2.0]);
        assert!((result - 3.0).abs() < 1e-6);
    }
}
