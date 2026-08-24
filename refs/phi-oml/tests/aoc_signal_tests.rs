//! Property-based tests for AOCSignal interference commutativity and to_complex magnitude.
//!
//! Feature: phi-ml-coreml-parity, Property 20: AOCSignal Interference Commutativity
//!
//! **Validates: Requirements 12.2, 12.3**

use phi_oml::phifly::AOCSignal;
use proptest::prelude::*;
use std::f32::consts::PI;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an arbitrary AOCSignal with phase in [0, 2*PI] and amplitude in [0, 10].
fn arb_aoc_signal() -> impl Strategy<Value = AOCSignal> {
    (0.0f32..=(2.0 * PI), 0.0f32..=10.0f32)
        .prop_map(|(phase, amplitude)| AOCSignal::new(phase, amplitude))
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 20: AOCSignal Interference Commutativity
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// For any two AOCSignal values a and b, `a.interfere(&b)` SHALL produce the same
    /// result as `b.interfere(&a)` within floating-point tolerance (1e-5).
    ///
    /// Interference uses vector addition in complex space, which is commutative.
    ///
    /// **Validates: Requirements 12.2, 12.3**
    #[test]
    fn prop_aoc_signal_interference_commutativity(
        a in arb_aoc_signal(),
        b in arb_aoc_signal(),
    ) {
        let ab = a.interfere(&b);
        let ba = b.interfere(&a);

        prop_assert!(
            (ab.amplitude - ba.amplitude).abs() < 1e-5,
            "Interference commutativity violated for amplitude: \
             a={:?}, b={:?}, a.interfere(&b).amplitude={}, b.interfere(&a).amplitude={}, diff={}",
            a, b, ab.amplitude, ba.amplitude, (ab.amplitude - ba.amplitude).abs()
        );

        prop_assert!(
            (ab.phase - ba.phase).abs() < 1e-5,
            "Interference commutativity violated for phase: \
             a={:?}, b={:?}, a.interfere(&b).phase={}, b.interfere(&a).phase={}, diff={}",
            a, b, ab.phase, ba.phase, (ab.phase - ba.phase).abs()
        );
    }

    /// For any AOCSignal with amplitude A, `to_complex()` SHALL return a Vec2 whose
    /// magnitude equals A within floating-point tolerance (1e-5).
    ///
    /// Since to_complex returns Vec2(amplitude * cos(phase), amplitude * sin(phase)),
    /// the magnitude is sqrt((A*cos)^2 + (A*sin)^2) = A * sqrt(cos^2 + sin^2) = A.
    ///
    /// **Validates: Requirements 12.2, 12.3**
    #[test]
    fn prop_aoc_signal_to_complex_magnitude_equals_amplitude(
        signal in arb_aoc_signal(),
    ) {
        let complex = signal.to_complex();
        let magnitude = complex.length();

        prop_assert!(
            (magnitude - signal.amplitude).abs() < 1e-5,
            "to_complex magnitude does not equal amplitude: \
             signal={:?}, complex={:?}, magnitude={}, amplitude={}, diff={}",
            signal, complex, magnitude, signal.amplitude, (magnitude - signal.amplitude).abs()
        );
    }
}
