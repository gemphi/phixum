//! Property-based tests for the CreateML Training Pipeline.
//!
//! Feature: phi-ml-coreml-parity, Property 15: Activation Function Output Constraints
//!
//! **Validates: Requirements 9.3**

#![cfg(feature = "training")]

use proptest::prelude::*;

use phi_ml::training::{ActivationType, Layer, Tensor};

/// Apply activation function to a vector of f32 values and return the output.
/// This uses the Layer forward pass which is the canonical implementation.
fn apply_activation(input: &[f32], activation: ActivationType) -> Vec<f32> {
    let tensor = Tensor::new(input.to_vec(), vec![input.len()]).unwrap();
    let layer = Layer::activation(activation);
    let output = layer.forward(&tensor).unwrap();
    output.data().to_vec()
}

/// Apply softmax to a vector of f32 values and return the output.
fn apply_softmax(input: &[f32]) -> Vec<f32> {
    let tensor = Tensor::new(input.to_vec(), vec![input.len()]).unwrap();
    let layer = Layer::softmax(0);
    let output = layer.forward(&tensor).unwrap();
    output.data().to_vec()
}

/// Strategy for generating f32 values that are finite and within a range
/// where activation functions don't saturate to exact boundary values in f32.
/// For sigmoid/tanh, values beyond ~18 saturate to exactly 1.0/-1.0 in f32.
fn bounded_f32() -> impl Strategy<Value = f32> {
    prop::num::f32::ANY.prop_filter_map("finite f32", |x| {
        if x.is_finite() {
            Some(x)
        } else {
            None
        }
    })
}

/// Strategy for f32 values in a range where sigmoid/tanh don't saturate.
/// f32::tanh() saturates to exactly ±1.0 for inputs beyond about ±9.
/// f32 sigmoid saturates to exactly 0.0 or 1.0 for inputs beyond about ±16.
/// Using [-8, 8] ensures strict (0,1) for sigmoid and (-1,1) for tanh in f32.
fn non_saturating_f32() -> impl Strategy<Value = f32> {
    -8.0f32..=8.0f32
}

/// Strategy for f32 values suitable for softmax (avoid overflow in exp).
fn softmax_safe_f32() -> impl Strategy<Value = f32> {
    -40.0f32..=40.0f32
}

proptest! {
    /// Property 15: Activation Function Output Constraints - ReLU
    ///
    /// For any valid f32 input tensor, applying ReLU SHALL produce all non-negative values.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_relu_output_non_negative(
        input in prop::collection::vec(bounded_f32(), 1..100)
    ) {
        let output = apply_activation(&input, ActivationType::ReLU);

        for (i, &val) in output.iter().enumerate() {
            prop_assert!(
                val >= 0.0,
                "ReLU output at index {} was {}, expected >= 0.0 (input was {})",
                i, val, input[i]
            );
        }
    }

    /// Property 15: Activation Function Output Constraints - Sigmoid
    ///
    /// For any valid f32 input tensor, applying Sigmoid SHALL produce values in (0, 1).
    /// Input range is constrained to [-15, 15] to avoid f32 saturation at boundaries.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_sigmoid_output_in_zero_one(
        input in prop::collection::vec(non_saturating_f32(), 1..100)
    ) {
        let output = apply_activation(&input, ActivationType::Sigmoid);

        for (i, &val) in output.iter().enumerate() {
            prop_assert!(
                val > 0.0 && val < 1.0,
                "Sigmoid output at index {} was {}, expected in (0, 1) (input was {})",
                i, val, input[i]
            );
        }
    }

    /// Property 15: Activation Function Output Constraints - Tanh
    ///
    /// For any valid f32 input tensor, applying Tanh SHALL produce values in (-1, 1).
    /// Input range is constrained to [-15, 15] to avoid f32 saturation at boundaries.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_tanh_output_in_neg_one_one(
        input in prop::collection::vec(non_saturating_f32(), 1..100)
    ) {
        let output = apply_activation(&input, ActivationType::Tanh);

        for (i, &val) in output.iter().enumerate() {
            prop_assert!(
                val > -1.0 && val < 1.0,
                "Tanh output at index {} was {}, expected in (-1, 1) (input was {})",
                i, val, input[i]
            );
        }
    }

    /// Property 15: Activation Function Output Constraints - Softmax
    ///
    /// For any valid f32 input tensor, applying Softmax SHALL produce values that sum to 1.0
    /// (within floating-point tolerance), and each element is in (0, 1].
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_softmax_sums_to_one(
        input in prop::collection::vec(softmax_safe_f32(), 1..100)
    ) {
        let output = apply_softmax(&input);

        // Each element should be in (0, 1]
        for (i, &val) in output.iter().enumerate() {
            prop_assert!(
                val > 0.0 && val <= 1.0,
                "Softmax output at index {} was {}, expected in (0, 1] (input was {})",
                i, val, input[i]
            );
        }

        // Sum should be approximately 1.0
        let sum: f32 = output.iter().sum();
        prop_assert!(
            (sum - 1.0).abs() < 1e-5,
            "Softmax output sum was {}, expected approximately 1.0",
            sum
        );
    }
}

// ─── Property 18: Early Stopping Convergence ────────────────────────────────
//
// **Validates: Requirements 9.7**
//
// Generate sequences of validation losses and patience threshold P.
// Assert training stops after P consecutive epochs without improvement
// below the best observed value.

use phi_ml::training::{
    EpochReport, LrSchedule, ModelBuilder, TrainingConfig, TrainingSession,
};
use phi_ml::training::model_builder::{LayerDef, LayerType, LossFunction, OptimizerConfig};

/// Helper to build a minimal TrainableModel for testing early stopping.
fn build_minimal_model() -> phi_ml::training::model_builder::TrainableModel {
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

/// Helper to construct a TrainingSession with a given patience and pre-populated
/// history of validation losses.
fn session_with_val_losses(patience: usize, val_losses: &[f32]) -> TrainingSession {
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

/// Strategy for generating non-negative finite f32 values suitable for loss values.
fn loss_value() -> impl Strategy<Value = f32> {
    0.0f32..100.0f32
}

proptest! {
    /// Property 18: Early Stopping Convergence - Triggers after P stagnant epochs
    ///
    /// Given a sequence of validation losses where the last P entries are all >= the
    /// best loss seen before that window, should_stop_early() SHALL return true.
    ///
    /// **Validates: Requirements 9.7**
    #[test]
    fn prop_early_stopping_triggers_after_patience_stagnation(
        patience in 1usize..10,
        // Generate a "good" prefix with at least 1 entry that establishes the best loss
        prefix_len in 1usize..10,
        prefix_losses in prop::collection::vec(loss_value(), 1..10),
        // The stagnation window: P entries all >= best in prefix
        stagnation_offset in prop::collection::vec(0.0f32..50.0f32, 1..10),
    ) {
        // Ensure prefix has exactly prefix_len entries
        let prefix: Vec<f32> = prefix_losses.iter().copied().take(prefix_len).collect();
        prop_assume!(!prefix.is_empty());

        // Find the best (minimum) loss in the prefix
        let best_in_prefix = prefix.iter().copied().fold(f32::INFINITY, f32::min);

        // Build stagnation window: P entries all >= best_in_prefix
        let stagnation: Vec<f32> = stagnation_offset
            .iter()
            .take(patience)
            .map(|&offset| best_in_prefix + offset) // offset >= 0, so stagnation >= best
            .collect();

        // We need exactly `patience` stagnation entries
        prop_assume!(stagnation.len() == patience);

        // Combine prefix + stagnation
        let mut all_losses = prefix.clone();
        all_losses.extend_from_slice(&stagnation);

        let session = session_with_val_losses(patience, &all_losses);

        prop_assert!(
            session.should_stop_early(),
            "Expected should_stop_early() == true with patience={}, prefix={:?}, stagnation={:?}, best_in_prefix={}",
            patience, prefix, stagnation, best_in_prefix
        );
    }

    /// Property 18: Early Stopping Convergence - Does NOT trigger when improvement exists
    ///
    /// Given a sequence of validation losses where at least one of the last P entries
    /// improves below the best loss seen before that window, should_stop_early() SHALL
    /// return false.
    ///
    /// **Validates: Requirements 9.7**
    #[test]
    fn prop_early_stopping_does_not_trigger_with_improvement(
        patience in 1usize..10,
        prefix_len in 1usize..10,
        prefix_losses in prop::collection::vec(loss_value(), 1..10),
        // Position within the window where improvement occurs
        improvement_pos in 0usize..10,
        improvement_amount in 0.001f32..10.0f32,
        stagnation_offset in prop::collection::vec(0.0f32..50.0f32, 1..10),
    ) {
        // Ensure prefix has exactly prefix_len entries
        let prefix: Vec<f32> = prefix_losses.iter().copied().take(prefix_len).collect();
        prop_assume!(!prefix.is_empty());

        // Find the best (minimum) loss in the prefix
        let best_in_prefix = prefix.iter().copied().fold(f32::INFINITY, f32::min);

        // Build a window of P entries, but inject one improvement
        let mut window: Vec<f32> = stagnation_offset
            .iter()
            .take(patience)
            .map(|&offset| best_in_prefix + offset)
            .collect();

        prop_assume!(window.len() == patience);

        // Inject an improvement at a valid position within the window
        let inject_pos = improvement_pos % patience;
        window[inject_pos] = best_in_prefix - improvement_amount; // strictly below best

        // Combine prefix + window
        let mut all_losses = prefix.clone();
        all_losses.extend_from_slice(&window);

        let session = session_with_val_losses(patience, &all_losses);

        prop_assert!(
            !session.should_stop_early(),
            "Expected should_stop_early() == false with patience={}, prefix={:?}, window={:?}, best_in_prefix={}, improvement at pos {}",
            patience, prefix, window, best_in_prefix, inject_pos
        );
    }

    /// Property 18: Early Stopping Convergence - Does NOT trigger with insufficient history
    ///
    /// When the number of validation loss entries is <= patience, should_stop_early()
    /// SHALL return false regardless of the loss values.
    ///
    /// **Validates: Requirements 9.7**
    #[test]
    fn prop_early_stopping_does_not_trigger_with_insufficient_history(
        patience in 1usize..10,
        losses in prop::collection::vec(loss_value(), 0..10),
    ) {
        // Ensure we have at most `patience` entries (not more)
        let truncated: Vec<f32> = losses.into_iter().take(patience).collect();

        let session = session_with_val_losses(patience, &truncated);

        prop_assert!(
            !session.should_stop_early(),
            "Expected should_stop_early() == false with patience={} and only {} history entries",
            patience, truncated.len()
        );
    }
}
