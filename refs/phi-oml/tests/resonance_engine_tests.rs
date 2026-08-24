//! Property-based tests for the ResonanceEngine trait and CpuResonanceEngine.
//!
//! Feature: phi-ml-coreml-parity, Property 13: CpuResonanceEngine Complex Multiplication
//! Feature: phi-ml-coreml-parity, Property 14: Zero-Input Resonance Identity
//!
//! **Validates: Requirements 8.4, 8.7**

use glam::Vec2;
use phi_ml::phifly::{CpuResonanceEngine, ResonanceEngine};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an f32 value in a bounded range to avoid overflow in multiplication.
fn arb_bounded_f32() -> impl Strategy<Value = f32> {
    -10.0f32..10.0f32
}

/// Generate an arbitrary Vec2 with bounded components in [-10, 10].
fn arb_bounded_vec2() -> impl Strategy<Value = Vec2> {
    (arb_bounded_f32(), arb_bounded_f32()).prop_map(|(x, y)| Vec2::new(x, y))
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 13: CpuResonanceEngine Complex Multiplication
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// For any Vec2 pairs (point_velocity, jitter_signal) in [-10, 10],
    /// CpuResonanceEngine::resonate computes the complex multiplication phase angle:
    ///   (a+bi)(c+di) = (ac-bd) + (ad+bc)i
    ///   result = atan2(ad+bc, ac-bd)
    ///
    /// Filters out cases where both re and im are very close to zero, since
    /// atan2 comparison becomes numerically unstable near the origin.
    ///
    /// **Validates: Requirements 8.4**
    #[test]
    fn prop_cpu_resonance_engine_complex_multiplication(
        point_velocity in arb_bounded_vec2(),
        jitter_signal in arb_bounded_vec2(),
        temporal_decay in arb_bounded_f32(),
    ) {
        let a = point_velocity.x;
        let b = point_velocity.y;
        let c = jitter_signal.x;
        let d = jitter_signal.y;

        // Compute expected complex multiplication result
        let expected_re = a * c - b * d;
        let expected_im = a * d + b * c;

        // Filter out cases where both re and im are very close to zero
        // (atan2 is well-defined but floating-point comparison is tricky near origin)
        prop_assume!(expected_re.abs() > 1e-6 || expected_im.abs() > 1e-6);

        let expected = expected_im.atan2(expected_re);

        let engine = CpuResonanceEngine::new(temporal_decay);
        let actual = engine.resonate(point_velocity, jitter_signal);

        prop_assert!(
            (actual - expected).abs() < 1e-6,
            "resonate({:?}, {:?}) = {} but expected atan2({}, {}) = {}, diff = {}",
            point_velocity, jitter_signal, actual, expected_im, expected_re, expected,
            (actual - expected).abs()
        );
    }
}

// ─── Property 14: Zero-Input Resonance Identity ─────────────────────────────

// Feature: phi-ml-coreml-parity, Property 14: Zero-Input Resonance Identity
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// For any temporal_decay value, CpuResonanceEngine::resonate(Vec2::ZERO, Vec2::ZERO)
    /// must return exactly 0.0. The zero-input identity holds regardless of engine configuration.
    ///
    /// **Validates: Requirements 8.7**
    #[test]
    fn prop_zero_input_resonance_identity(
        temporal_decay in arb_bounded_f32(),
    ) {
        let engine = CpuResonanceEngine::new(temporal_decay);
        let result = engine.resonate(Vec2::ZERO, Vec2::ZERO);
        prop_assert_eq!(result, 0.0,
            "resonate(ZERO, ZERO) must be 0.0 for any temporal_decay={}, got {}",
            temporal_decay, result);
    }
}
