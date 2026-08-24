//! Phiton resonance calculation using phical quantum types.
//!
//! Implements the resonance calculation as atan2-based phase encoding
//! followed by complex multiplication, returning the real component.

use phical::qnt::PhiTon;

/// Calculate resonance between a state and a signal.
///
/// The algorithm:
/// 1. Compute phase = atan2(signal.chi, signal.phi)
/// 2. Encode phase as complex: PhiTon::new(phase.cos(), phase.sin())
/// 3. Multiply state by encoded phase
/// 4. Return the real component (phi) of the result
pub fn calculate_resonance(state: &PhiTon, signal: &PhiTon) -> f64 {
    let phase = signal.chi.atan2(signal.phi);
    let encoded = PhiTon::new(phase.cos(), phase.sin());
    let result = state.mul(&encoded);
    result.phi
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resonance_identity_signal() {
        // Signal at (1, 0) has phase 0, so encoded = (1, 0)
        // state.mul((1,0)) = state itself
        let state = PhiTon::new(0.5, 0.3);
        let signal = PhiTon::new(1.0, 0.0);
        let result = calculate_resonance(&state, &signal);
        assert!((result - state.phi).abs() < 1e-10);
    }

    #[test]
    fn test_resonance_orthogonal_signal() {
        // Signal at (0, 1) has phase PI/2, so encoded = (cos(PI/2), sin(PI/2)) ≈ (0, 1)
        // state.mul((0,1)) = (-state.chi, state.phi)
        // So the real component of the result is -state.chi
        let state = PhiTon::new(0.5, 0.3);
        let signal = PhiTon::new(0.0, 1.0);
        let result = calculate_resonance(&state, &signal);
        assert!((result - (-state.chi)).abs() < 1e-10);
    }

    #[test]
    fn test_resonance_zero_state() {
        let state = PhiTon::new(0.0, 0.0);
        let signal = PhiTon::new(1.0, 1.0);
        let result = calculate_resonance(&state, &signal);
        assert!(result.abs() < 1e-10);
    }
}
