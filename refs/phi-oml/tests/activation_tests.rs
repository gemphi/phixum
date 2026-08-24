//! Property-based tests for activation function output constraints.
//!
//! Feature: phi-ml-coreml-parity, Property 15: Activation Function Output Constraints
//!
//! **Validates: Requirements 9.3**

#![cfg(feature = "training")]

use phi_oml::training::model_builder::ActivationType;
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an f32 value in a wide range for ReLU testing (any finite value works).
fn arb_f32_wide() -> impl Strategy<Value = f32> {
    -1000.0f32..1000.0f32
}

/// Generate an f32 value in a range where sigmoid stays strictly in (0, 1) in f32.
/// For |x| > ~16, sigmoid saturates to 0.0 or 1.0 in f32 representation.
fn arb_f32_sigmoid_range() -> impl Strategy<Value = f32> {
    -15.0f32..15.0f32
}

/// Generate an f32 value in a range where tanh stays strictly in (-1, 1) in f32.
/// For |x| > ~9, tanh saturates to -1.0 or 1.0 in f32 representation.
fn arb_f32_tanh_range() -> impl Strategy<Value = f32> {
    -8.0f32..8.0f32
}

/// Generate an f32 value in a bounded range for softmax testing.
fn arb_bounded_f32() -> impl Strategy<Value = f32> {
    -20.0f32..20.0f32
}

/// Generate a non-empty Vec<f32> of bounded values for softmax testing.
/// Length is bounded to [1, 64] to keep tests fast.
fn arb_f32_vec() -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(arb_bounded_f32(), 1..=64)
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 15: Activation Function Output Constraints
proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// For any f32 input x in [-1000, 1000], ReLU(x) >= 0.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_relu_output_non_negative(x in arb_f32_wide()) {
        let result = ActivationType::ReLU.apply(x);
        prop_assert!(
            result >= 0.0,
            "ReLU({}) = {} but expected >= 0.0",
            x, result
        );
    }

    /// For any f32 input x in [-15, 15], Sigmoid(x) is in the open interval (0, 1).
    /// The range is constrained to avoid f32 saturation at the bounds.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_sigmoid_output_in_zero_one(x in arb_f32_sigmoid_range()) {
        let result = ActivationType::Sigmoid.apply(x);
        prop_assert!(
            result > 0.0 && result < 1.0,
            "Sigmoid({}) = {} but expected in (0, 1)",
            x, result
        );
    }

    /// For any f32 input x in [-8, 8], Tanh(x) is in the open interval (-1, 1).
    /// The range is constrained to avoid f32 saturation at the bounds.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_tanh_output_in_neg_one_one(x in arb_f32_tanh_range()) {
        let result = ActivationType::Tanh.apply(x);
        prop_assert!(
            result > -1.0 && result < 1.0,
            "Tanh({}) = {} but expected in (-1, 1)",
            x, result
        );
    }

    /// For any non-empty Vec<f32> of bounded values, Softmax output sums to 1.0
    /// within floating-point tolerance (1e-5).
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_softmax_sums_to_one(input in arb_f32_vec()) {
        let result = ActivationType::Softmax.apply_slice(&input);

        // All softmax outputs must be positive
        for (i, &val) in result.iter().enumerate() {
            prop_assert!(
                val > 0.0,
                "Softmax output[{}] = {} but expected > 0.0 for input {:?}",
                i, val, &input
            );
        }

        // Sum must be approximately 1.0
        let sum: f32 = result.iter().sum();
        prop_assert!(
            (sum - 1.0).abs() < 1e-5,
            "Softmax sum = {} but expected ~1.0 for input of length {}, diff = {}",
            sum, input.len(), (sum - 1.0).abs()
        );
    }

    /// For any f32 input x in [-1000, 1000], GELU(x) >= -0.17.
    /// The GELU function has a minimum value of approximately -0.17 near x ≈ -0.68.
    ///
    /// **Validates: Requirements 9.3**
    #[test]
    fn prop_gelu_output_lower_bound(x in arb_f32_wide()) {
        let result = ActivationType::GELU.apply(x);
        prop_assert!(
            result >= -0.17,
            "GELU({}) = {} but expected >= -0.17",
            x, result
        );
    }
}
