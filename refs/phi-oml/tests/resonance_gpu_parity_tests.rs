//! Property-based tests for GPU/CPU resonance numerical parity.
//!
//! Feature: phi-ml-coreml-parity, Property 19: GPU/CPU Resonance Numerical Parity
//!
//! **Validates: Requirements 11.7, 11.3**

use glam::Vec2;
use phi_ml::compute::ResonanceGpuPipeline;
use phi_ml::phifly::resonance::cpu_resonance_batch;
use phi_ml::phifly::AOCSignal;
use proptest::prelude::*;
use std::f32::consts::PI;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an arbitrary AOCSignal with phase in [0, 2*PI] and amplitude in [0, 10].
fn arb_aoc_signal() -> impl Strategy<Value = AOCSignal> {
    (0.0f32..=(2.0 * PI), 0.0f32..=10.0f32)
        .prop_map(|(phase, amplitude)| AOCSignal::new(phase, amplitude))
}

/// Generate a Vec of AOCSignals with length in [1, 128].
fn arb_signal_array() -> impl Strategy<Value = Vec<AOCSignal>> {
    proptest::collection::vec(arb_aoc_signal(), 1..=128)
}

/// Generate an arbitrary jitter Vec2 with components in [-5, 5].
fn arb_jitter() -> impl Strategy<Value = Vec2> {
    (-5.0f32..=5.0f32, -5.0f32..=5.0f32).prop_map(|(x, y)| Vec2::new(x, y))
}

// ─── Helper ─────────────────────────────────────────────────────────────────

/// Attempt to create a GPU pipeline. Returns None if GPU is unavailable.
fn try_gpu_pipeline() -> Option<ResonanceGpuPipeline> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    rt.block_on(async { ResonanceGpuPipeline::new().await.ok() })
}

/// Dispatch signals on the GPU pipeline synchronously.
fn gpu_dispatch(pipeline: &ResonanceGpuPipeline, signals: &[AOCSignal], jitter: Vec2) -> Vec<f32> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async { pipeline.dispatch(signals, jitter).await.unwrap() })
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 19: GPU/CPU Resonance Numerical Parity
proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// For any array of AOCSignals and jitter Vec2, the GPU pipeline dispatch output
    /// SHALL match the CpuResonanceEngine::resonate output element-wise within 1e-5
    /// tolerance.
    ///
    /// Skips the test if GPU hardware is unavailable.
    ///
    /// **Validates: Requirements 11.7, 11.3**
    #[test]
    fn prop_gpu_cpu_resonance_numerical_parity(
        signals in arb_signal_array(),
        jitter in arb_jitter(),
    ) {
        // Skip test if GPU hardware is unavailable
        let pipeline = try_gpu_pipeline();
        prop_assume!(pipeline.is_some(), "GPU hardware unavailable, skipping test");
        let pipeline = pipeline.unwrap();

        // Compute CPU reference
        let cpu_results = cpu_resonance_batch(&signals, jitter);

        // Compute GPU results
        let gpu_results = gpu_dispatch(&pipeline, &signals, jitter);

        // Assert element-wise parity within tolerance
        prop_assert_eq!(
            gpu_results.len(),
            cpu_results.len(),
            "Output length mismatch: GPU={}, CPU={}",
            gpu_results.len(),
            cpu_results.len()
        );

        for (i, (gpu, cpu)) in gpu_results.iter().zip(cpu_results.iter()).enumerate() {
            prop_assert!(
                (gpu - cpu).abs() < 1e-5,
                "Numerical parity violated at index {}: GPU={}, CPU={}, diff={}",
                i, gpu, cpu, (gpu - cpu).abs()
            );
        }
    }
}
