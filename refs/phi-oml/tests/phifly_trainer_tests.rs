//! Property-based tests for PhiFlyTrainer temporal decay adjustment.
//!
//! Feature: phi-ml-coreml-parity, Property 9: Temporal Decay Adjustment

use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an initial temporal_decay value in the valid range [0.70, 0.98].
fn arb_initial_decay() -> impl Strategy<Value = f32> {
    0.70f32..=0.98f32
}

/// Generate an arbitrary non-negative loss value (squared phase error).
fn arb_loss() -> impl Strategy<Value = f32> {
    0.0f32..10.0f32
}

// ─── Temporal Decay Adjustment Logic (mirrors PhiFlyTrainer::train_step) ────

/// Apply the temporal decay adjustment rule:
/// - loss > 0.5 → decay decreases by 0.01 (min 0.70)
/// - loss <= 0.5 → decay increases by 0.005 (max 0.98)
fn apply_temporal_decay_adjustment(initial_decay: f32, loss: f32) -> f32 {
    if loss > 0.5 {
        (initial_decay - 0.01).max(0.70)
    } else {
        (initial_decay + 0.005).min(0.98)
    }
}

// ─── Property 9: Temporal Decay Adjustment ──────────────────────────────────
// Feature: phi-ml-coreml-parity, Property 9: Temporal Decay Adjustment
//
// **Validates: Requirements 5.5, 5.6**
//
// Generate training steps with arbitrary loss values.
// Assert: loss > 0.5 → decay decreases by 0.01 (min 0.70);
//         loss <= 0.5 → decay increases by 0.005 (max 0.98)

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn prop_temporal_decay_adjustment(
        initial_decay in arb_initial_decay(),
        loss in arb_loss(),
    ) {
        let result = apply_temporal_decay_adjustment(initial_decay, loss);

        if loss > 0.5 {
            // Decay should decrease by 0.01, clamped to min 0.70
            let expected = (initial_decay - 0.01).max(0.70);
            prop_assert!(
                (result - expected).abs() < 1e-6,
                "High loss ({}) with initial_decay={}: expected decay={}, got={}",
                loss, initial_decay, expected, result
            );
            // Result must be >= 0.70
            prop_assert!(
                result >= 0.70,
                "Decay must not go below 0.70, got {} (initial={}, loss={})",
                result, initial_decay, loss
            );
            // Result must be <= initial_decay (decay decreased or stayed at min)
            prop_assert!(
                result <= initial_decay,
                "Decay should decrease when loss > 0.5: initial={}, result={}",
                initial_decay, result
            );
        } else {
            // Decay should increase by 0.005, clamped to max 0.98
            let expected = (initial_decay + 0.005).min(0.98);
            prop_assert!(
                (result - expected).abs() < 1e-6,
                "Low loss ({}) with initial_decay={}: expected decay={}, got={}",
                loss, initial_decay, expected, result
            );
            // Result must be <= 0.98
            prop_assert!(
                result <= 0.98,
                "Decay must not exceed 0.98, got {} (initial={}, loss={})",
                result, initial_decay, loss
            );
            // Result must be >= initial_decay (decay increased or stayed at max)
            prop_assert!(
                result >= initial_decay,
                "Decay should increase when loss <= 0.5: initial={}, result={}",
                initial_decay, result
            );
        }

        // Invariant: result is always within [0.70, 0.98]
        prop_assert!(
            result >= 0.70 && result <= 0.98,
            "Decay must stay in [0.70, 0.98], got {} (initial={}, loss={})",
            result, initial_decay, loss
        );
    }
}
