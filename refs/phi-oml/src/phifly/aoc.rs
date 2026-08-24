//! AOC Signal — phase and amplitude encoding for the PhiFly resonance engine.
//!
//! An AOCSignal represents a signal in polar form (phase + amplitude). Interference
//! between signals uses vector-addition: convert to complex, sum, convert back to polar.

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// AOC Signal — phase and amplitude encoding.
///
/// Represents a signal in polar form. The `phase` is in radians and `amplitude`
/// is a non-negative scalar magnitude.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AOCSignal {
    /// Phase angle in radians.
    pub phase: f32,
    /// Signal amplitude (non-negative).
    pub amplitude: f32,
}

impl AOCSignal {
    /// Create a new AOCSignal with the given phase and amplitude.
    pub fn new(phase: f32, amplitude: f32) -> Self {
        Self { phase, amplitude }
    }

    /// Convert this signal to its complex (real, imaginary) Vec2 representation.
    ///
    /// Returns `Vec2(amplitude * cos(phase), amplitude * sin(phase))`.
    pub fn to_complex(&self) -> Vec2 {
        Vec2::new(
            self.amplitude * self.phase.cos(),
            self.amplitude * self.phase.sin(),
        )
    }

    /// Vector-addition interference of two signals.
    ///
    /// Converts both signals to complex form, sums the complex values,
    /// then converts back to polar (phase, amplitude).
    pub fn interfere(&self, other: &AOCSignal) -> AOCSignal {
        let a = self.to_complex();
        let b = other.to_complex();

        let sum = a + b;

        let phase = sum.y.atan2(sum.x);
        let amplitude = sum.length();

        AOCSignal { phase, amplitude }
    }

    /// Superpose multiple signals via vector-addition.
    ///
    /// Converts all signals to complex, sums them, and converts back to polar.
    pub fn superpose(signals: &[AOCSignal]) -> AOCSignal {
        let mut sum = Vec2::ZERO;

        for signal in signals {
            sum += signal.to_complex();
        }

        let phase = sum.y.atan2(sum.x);
        let amplitude = sum.length();

        AOCSignal { phase, amplitude }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    // --- to_complex tests ---

    #[test]
    fn test_to_complex_zero_phase() {
        let signal = AOCSignal::new(0.0, 1.0);
        let complex = signal.to_complex();
        assert!((complex.x - 1.0).abs() < 1e-6);
        assert!(complex.y.abs() < 1e-6);
    }

    #[test]
    fn test_to_complex_pi_half_phase() {
        let signal = AOCSignal::new(PI / 2.0, 1.0);
        let complex = signal.to_complex();
        assert!(complex.x.abs() < 1e-6);
        assert!((complex.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_to_complex_pi_phase() {
        let signal = AOCSignal::new(PI, 1.0);
        let complex = signal.to_complex();
        assert!((complex.x - (-1.0)).abs() < 1e-6);
        assert!(complex.y.abs() < 1e-5);
    }

    #[test]
    fn test_to_complex_amplitude_scaling() {
        let signal = AOCSignal::new(0.0, 3.0);
        let complex = signal.to_complex();
        assert!((complex.x - 3.0).abs() < 1e-6);
        assert!(complex.y.abs() < 1e-6);
    }

    #[test]
    fn test_to_complex_zero_amplitude() {
        let signal = AOCSignal::new(1.5, 0.0);
        let complex = signal.to_complex();
        assert!(complex.x.abs() < 1e-6);
        assert!(complex.y.abs() < 1e-6);
    }

    #[test]
    fn test_to_complex_magnitude_equals_amplitude() {
        let signal = AOCSignal::new(1.2, 2.5);
        let complex = signal.to_complex();
        assert!((complex.length() - 2.5).abs() < 1e-5);
    }

    // --- interfere tests ---

    #[test]
    fn test_interfere_same_phase_constructive() {
        let a = AOCSignal::new(0.0, 1.0);
        let b = AOCSignal::new(0.0, 1.0);
        let result = a.interfere(&b);
        assert!((result.amplitude - 2.0).abs() < 1e-6);
        assert!(result.phase.abs() < 1e-6);
    }

    #[test]
    fn test_interfere_opposite_phase_destructive() {
        let a = AOCSignal::new(0.0, 1.0);
        let b = AOCSignal::new(PI, 1.0);
        let result = a.interfere(&b);
        assert!(result.amplitude < 1e-5);
    }

    #[test]
    fn test_interfere_orthogonal_phases() {
        let a = AOCSignal::new(0.0, 1.0);
        let b = AOCSignal::new(PI / 2.0, 1.0);
        let result = a.interfere(&b);
        // sqrt(1^2 + 1^2) = sqrt(2)
        assert!((result.amplitude - std::f32::consts::SQRT_2).abs() < 1e-5);
        // atan2(1, 1) = PI/4
        assert!((result.phase - PI / 4.0).abs() < 1e-5);
    }

    #[test]
    fn test_interfere_commutativity() {
        let a = AOCSignal::new(0.5, 2.0);
        let b = AOCSignal::new(1.5, 3.0);
        let ab = a.interfere(&b);
        let ba = b.interfere(&a);
        assert!((ab.phase - ba.phase).abs() < 1e-5);
        assert!((ab.amplitude - ba.amplitude).abs() < 1e-5);
    }

    #[test]
    fn test_interfere_with_zero_amplitude() {
        let a = AOCSignal::new(1.0, 2.0);
        let b = AOCSignal::new(0.0, 0.0);
        let result = a.interfere(&b);
        assert!((result.amplitude - 2.0).abs() < 1e-5);
        assert!((result.phase - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_interfere_partial_destructive() {
        // Two signals at same phase but different amplitudes
        let a = AOCSignal::new(0.0, 3.0);
        let b = AOCSignal::new(PI, 1.0);
        let result = a.interfere(&b);
        // 3 - 1 = 2 amplitude at phase 0
        assert!((result.amplitude - 2.0).abs() < 1e-5);
        assert!(result.phase.abs() < 1e-5);
    }

    // --- superpose tests ---

    #[test]
    fn test_superpose_empty() {
        let result = AOCSignal::superpose(&[]);
        assert!(result.amplitude.abs() < 1e-6);
    }

    #[test]
    fn test_superpose_single() {
        let signal = AOCSignal::new(1.0, 2.0);
        let result = AOCSignal::superpose(&[signal]);
        assert!((result.phase - signal.phase).abs() < 1e-6);
        assert!((result.amplitude - signal.amplitude).abs() < 1e-6);
    }

    #[test]
    fn test_superpose_matches_interfere_for_two_signals() {
        let a = AOCSignal::new(0.3, 1.5);
        let b = AOCSignal::new(2.1, 0.8);
        let interfered = a.interfere(&b);
        let superposed = AOCSignal::superpose(&[a, b]);
        assert!((interfered.phase - superposed.phase).abs() < 1e-5);
        assert!((interfered.amplitude - superposed.amplitude).abs() < 1e-5);
    }
}
