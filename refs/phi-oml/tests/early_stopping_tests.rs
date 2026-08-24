//! Property-based tests for early stopping convergence.
//!
//! Feature: phi-ml-coreml-parity, Property 18: Early Stopping Convergence
//!
//! **Validates: Requirements 9.7**
//!
//! Generate sequences of validation losses and patience threshold P.
//! Assert training stops after P consecutive epochs without improvement
//! below best observed value.

#![cfg(feature = "training")]

use proptest::prelude::*;

use phi_oml::training::{
    EpochReport, LrSchedule, TrainingConfig, TrainingSession,
};
use phi_oml::training::{
    LayerDef, LayerType, LossFunction, ModelBuilder, OptimizerConfig,
};

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Build a minimal TrainableModel for testing (we only need the session's
/// early stopping logic, not actual training).
fn build_minimal_model() -> phi_oml::training::TrainableModel {
    ModelBuilder::new()
        .add_layer(LayerDef {
            layer_type: LayerType::Dense {
                input_dim: 2,
                output_dim: 2,
            },
            activation: None,
        })
        .loss(LossFunction::MSE)
        .optimizer(OptimizerConfig::SGD {
            lr: 0.01,
            momentum: 0.0,
        })
        .build()
        .unwrap()
}

/// Create a TrainingSession with the given patience and manually push
/// EpochReports with the provided validation losses.
fn build_session_with_val_losses(patience: usize, val_losses: &[f32]) -> TrainingSession {
    let model = build_minimal_model();
    let config = TrainingConfig {
        epochs: 100,
        validation_split: 0.2,
        early_stopping_patience: Some(patience),
        learning_rate_schedule: LrSchedule::Constant,
    };
    let mut session = TrainingSession::new(model, config);

    for (i, &val_loss) in val_losses.iter().enumerate() {
        session.history.push(EpochReport {
            epoch: i,
            train_loss: 0.5, // irrelevant for early stopping
            val_loss: Some(val_loss),
            learning_rate: 0.01,
        });
    }

    session
}

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a patience value in [1, 10].
fn arb_patience() -> impl Strategy<Value = usize> {
    1usize..=10usize
}

/// Generate a validation loss value (positive finite float).
fn arb_val_loss() -> impl Strategy<Value = f32> {
    0.001f32..100.0f32
}

/// Generate a sequence of validation losses with length in [1, 30].
fn arb_val_loss_sequence() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(arb_val_loss(), 1..=30)
}

/// Generate a sequence that is guaranteed to trigger early stopping:
/// - A "best" loss at the start
/// - Followed by P losses that are all >= best
fn arb_triggering_sequence(
) -> impl Strategy<Value = (usize, Vec<f32>)> {
    arb_patience().prop_flat_map(|patience| {
        // Generate a best loss value
        let best_loss = 0.01f32..10.0f32;
        // Generate P non-improving losses (each >= best)
        let non_improving = prop::collection::vec(0.0f32..50.0f32, patience..=patience);

        (Just(patience), best_loss, non_improving).prop_map(
            move |(p, best, offsets)| {
                // Build sequence: best loss first, then P losses >= best
                let mut losses = vec![best];
                for offset in offsets {
                    losses.push(best + offset); // guaranteed >= best
                }
                (p, losses)
            },
        )
    })
}

/// Generate a sequence that should NOT trigger early stopping:
/// - Losses that keep improving (at least one improvement in the last P epochs)
fn arb_improving_sequence(
) -> impl Strategy<Value = (usize, Vec<f32>)> {
    arb_patience().prop_flat_map(|patience| {
        // Generate enough losses so len > patience, with the last entry being
        // a new best (strictly less than all previous)
        let prefix_len = (patience + 1)..=(patience + 10);
        prefix_len.prop_flat_map(move |len| {
            prop::collection::vec(1.0f32..100.0f32, len..=len).prop_map(move |mut losses| {
                // Make the last loss strictly the minimum to ensure improvement
                let current_min = losses.iter().copied().fold(f32::INFINITY, f32::min);
                let last_idx = losses.len() - 1;
                losses[last_idx] = current_min * 0.5; // strictly better
                (patience, losses)
            })
        })
    })
}

// ─── Property 18: Early Stopping Convergence ────────────────────────────────
//
// **Validates: Requirements 9.7**
//
// Generate sequences of validation losses and patience threshold P.
// Assert training stops after P consecutive epochs without improvement
// below best observed value.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// When the last P validation losses are all >= the best loss seen before
    /// that window, should_stop_early() must return true.
    #[test]
    fn prop_early_stopping_triggers_after_patience_exhausted(
        (patience, val_losses) in arb_triggering_sequence()
    ) {
        let session = build_session_with_val_losses(patience, &val_losses);

        prop_assert!(
            session.should_stop_early(),
            "Expected early stopping to trigger with patience={}, losses={:?}",
            patience, val_losses
        );
    }

    /// When there is at least one improvement in the recent window,
    /// should_stop_early() must return false.
    #[test]
    fn prop_early_stopping_does_not_trigger_when_improving(
        (patience, val_losses) in arb_improving_sequence()
    ) {
        let session = build_session_with_val_losses(patience, &val_losses);

        prop_assert!(
            !session.should_stop_early(),
            "Expected early stopping NOT to trigger with patience={}, losses={:?}",
            patience, val_losses
        );
    }

    /// For any sequence of validation losses and patience P:
    /// - If len <= P, should_stop_early() returns false
    /// - If len > P, the result depends on whether the last P losses improved
    #[test]
    fn prop_early_stopping_respects_patience_threshold(
        patience in arb_patience(),
        val_losses in arb_val_loss_sequence(),
    ) {
        let session = build_session_with_val_losses(patience, &val_losses);
        let result = session.should_stop_early();

        if val_losses.len() <= patience {
            // Not enough history to trigger early stopping
            prop_assert!(
                !result,
                "should_stop_early must be false when history len ({}) <= patience ({})",
                val_losses.len(), patience
            );
        } else {
            // Verify the result matches the expected logic:
            // Find best loss before the last `patience` entries
            let cutoff = val_losses.len() - patience;
            let best_before_window = val_losses[..cutoff]
                .iter()
                .copied()
                .fold(f32::INFINITY, f32::min);

            // Check if all recent losses failed to improve
            let recent = &val_losses[cutoff..];
            let all_non_improving = recent.iter().all(|&loss| loss >= best_before_window);

            prop_assert_eq!(
                result,
                all_non_improving,
                "Mismatch: patience={}, losses={:?}, cutoff={}, best_before={}, recent={:?}",
                patience, val_losses, cutoff, best_before_window, recent
            );
        }
    }

    /// Early stopping should never trigger when patience is configured but
    /// there are no validation losses in the history.
    #[test]
    fn prop_early_stopping_false_with_no_val_losses(
        patience in arb_patience(),
    ) {
        let model = build_minimal_model();
        let config = TrainingConfig {
            epochs: 100,
            validation_split: 0.2,
            early_stopping_patience: Some(patience),
            learning_rate_schedule: LrSchedule::Constant,
        };
        let session = TrainingSession::new(model, config);

        prop_assert!(
            !session.should_stop_early(),
            "should_stop_early must be false with empty history"
        );
    }
}
