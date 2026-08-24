//! Property-based tests for MockActiveVision.
//!
//! Feature: phi-ml-coreml-parity, Property 11: MockActiveVision Twitch Correctness
//! Feature: phi-ml-coreml-parity, Property 12: MockActiveVision Step Count State Machine
//!
//! **Validates: Requirements 6.2, 6.3, 6.4, 6.6**

use glam::Vec2;
use phi_ml::phifly::{ActiveVision, MockActiveVision};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a positive jitter amplitude in range [0.01, 10.0].
fn arb_amplitude() -> impl Strategy<Value = f32> {
    0.01f32..10.0f32
}

/// Generate a call count in range [0, 100].
fn arb_call_count() -> impl Strategy<Value = u32> {
    0u32..100u32
}

/// Generate a sequence of operations where true = twitch, false = saccade.
fn arb_operation_sequence() -> impl Strategy<Value = Vec<bool>> {
    prop::collection::vec(any::<bool>(), 1..50)
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 11: MockActiveVision Twitch Correctness
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// For any positive amplitude A and call count N, calling twitch() N+1 times
    /// on a MockActiveVision(A) should produce a result on the N-th call (0-indexed)
    /// equal to Vec2(cos(N * 0.2) * A, sin(N * 0.2) * A), and the magnitude of
    /// that vector should be <= A (within floating-point tolerance).
    ///
    /// **Validates: Requirements 6.2, 6.6**
    #[test]
    fn prop_mock_active_vision_twitch_correctness(
        amplitude in arb_amplitude(),
        call_count in arb_call_count(),
    ) {
        let mut mock = MockActiveVision::new(amplitude);

        // Call twitch() call_count+1 times, keeping the last result
        // The N-th call (0-indexed) uses step_count = N before incrementing
        let mut result = Vec2::ZERO;
        for _ in 0..=call_count {
            result = mock.twitch();
        }

        // The last call was at step_count = call_count (0-indexed)
        // t = call_count * 0.2
        let t = call_count as f32 * 0.2;
        let expected = Vec2::new(t.cos() * amplitude, t.sin() * amplitude);

        // Assert the N-th twitch returns the expected value (within tolerance)
        let diff = (result - expected).length();
        prop_assert!(
            diff < 1e-5,
            "twitch() at step {} with amplitude {} returned {:?}, expected {:?}, diff = {}",
            call_count, amplitude, result, expected, diff
        );

        // Assert magnitude <= amplitude (within floating-point tolerance)
        let magnitude = result.length();
        prop_assert!(
            magnitude <= amplitude + 1e-5,
            "twitch() magnitude {} exceeds amplitude {} at step {}",
            magnitude, amplitude, call_count
        );
    }
}

// Feature: phi-ml-coreml-parity, Property 12: MockActiveVision Step Count State Machine
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// For any sequence of twitch/saccade operations applied to a MockActiveVision,
    /// the step_count must equal the number of twitch() calls since the last saccade()
    /// (or since construction if no saccade has occurred).
    ///
    /// This validates that:
    /// - twitch() increments step_count by 1 (Requirement 6.3)
    /// - saccade() resets step_count to 0 (Requirement 6.4)
    ///
    /// **Validates: Requirements 6.3, 6.4**
    #[test]
    fn prop_mock_active_vision_step_count_state_machine(
        amplitude in arb_amplitude(),
        operations in arb_operation_sequence(),
    ) {
        let mut mock = MockActiveVision::new(amplitude);

        // Track expected step_count: count of twitch calls since last saccade (or construction)
        let mut expected_step_count: u32 = 0;

        for &is_twitch in &operations {
            if is_twitch {
                mock.twitch();
                expected_step_count += 1;
            } else {
                mock.saccade();
                expected_step_count = 0;
            }

            prop_assert_eq!(
                mock.step_count, expected_step_count,
                "After applying operation (twitch={}), step_count={} but expected={}",
                is_twitch, mock.step_count, expected_step_count
            );
        }
    }
}
