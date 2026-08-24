//! Property-based tests for MLCompute selection and comparison layers.
//!
//! Feature: phi-ml-apple-task-apis, Task 18.3
//! - Property 31: Selection Layer Correctness
//! - Property 32: Comparison-Selection Composition
//!
//! **Validates: Requirements 19.2, 19.6**

use proptest::prelude::*;

use phi_oml::training::layers::{ComparisonOp, MLCComparisonLayer, MLCSelectionLayer};

// ─── Generators ─────────────────────────────────────────────────────────────

/// Strategy for generating finite f64 values suitable for tensor elements.
fn arb_f64() -> impl Strategy<Value = f64> {
    prop::num::f64::NORMAL
}

/// Strategy for generating condition values in [0.0, 1.0].
fn arb_condition_value() -> impl Strategy<Value = f64> {
    0.0f64..=1.0f64
}

/// Strategy for generating matched-length tensors (condition, a, b) for selection.
/// Returns (condition, a, b) where all have the same length.
fn arb_selection_inputs() -> impl Strategy<Value = (Vec<f64>, Vec<f64>, Vec<f64>)> {
    (1usize..=100).prop_flat_map(|len| {
        (
            proptest::collection::vec(arb_condition_value(), len),
            proptest::collection::vec(arb_f64(), len),
            proptest::collection::vec(arb_f64(), len),
        )
    })
}

/// Strategy for generating matched-length tensor pairs (a, b) for comparison.
/// Returns (a, b) where both have the same length.
fn arb_comparison_inputs() -> impl Strategy<Value = (Vec<f64>, Vec<f64>)> {
    (1usize..=100).prop_flat_map(|len| {
        (
            proptest::collection::vec(arb_f64(), len),
            proptest::collection::vec(arb_f64(), len),
        )
    })
}

// ─── Property 31: Selection Layer Correctness ───────────────────────────────
// **Validates: Requirements 19.2**
//
// For all valid input tensors (condition, a, b) of the same length, the selection
// layer output[i] == a[i] if condition[i] > 0.5, else output[i] == b[i].

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// Property 31: Selection Layer Correctness
    ///
    /// For all valid input tensors (condition, a, b) of the same length,
    /// the MLCSelectionLayer output satisfies:
    ///   output[i] == a[i] if condition[i] > 0.5
    ///   output[i] == b[i] if condition[i] <= 0.5
    ///
    /// **Validates: Requirements 19.2**
    #[test]
    fn prop_selection_layer_correctness(
        (condition, a, b) in arb_selection_inputs()
    ) {
        let layer = MLCSelectionLayer::new();
        let output = layer.forward(&condition, &a, &b).unwrap();

        // Output length must match input length
        prop_assert_eq!(
            output.len(),
            condition.len(),
            "Output length {} doesn't match input length {}",
            output.len(),
            condition.len()
        );

        // Verify element-wise selection correctness
        for i in 0..output.len() {
            if condition[i] > 0.5 {
                prop_assert_eq!(
                    output[i], a[i],
                    "At index {}: condition={} > 0.5, expected output=a[i]={}, got {}",
                    i, condition[i], a[i], output[i]
                );
            } else {
                prop_assert_eq!(
                    output[i], b[i],
                    "At index {}: condition={} <= 0.5, expected output=b[i]={}, got {}",
                    i, condition[i], b[i], output[i]
                );
            }
        }
    }
}

// ─── Property 32: Comparison-Selection Composition ──────────────────────────
// **Validates: Requirements 19.6**
//
// For all valid input tensors (a, b) of the same length, applying
// MLCComparisonLayer with ComparisonOp::Greater to get a condition, then
// applying MLCSelectionLayer with that condition, produces output where
// output[i] == a[i] if a[i] > b[i], else output[i] == b[i] (element-wise max).

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// Property 32: Comparison-Selection Composition
    ///
    /// For all valid input tensors (a, b) of the same length, applying
    /// MLCComparisonLayer(Greater) then MLCSelectionLayer produces:
    ///   output[i] == a[i] if a[i] > b[i]
    ///   output[i] == b[i] otherwise
    /// This is equivalent to element-wise max behavior.
    ///
    /// **Validates: Requirements 19.6**
    #[test]
    fn prop_comparison_selection_composition(
        (a, b) in arb_comparison_inputs()
    ) {
        let comparison = MLCComparisonLayer::new(ComparisonOp::Greater);
        let selection = MLCSelectionLayer::new();

        // Step 1: Compare a > b to get condition tensor
        let condition = comparison.forward(&a, &b).unwrap();

        // Verify condition tensor has correct length
        prop_assert_eq!(
            condition.len(),
            a.len(),
            "Condition length {} doesn't match input length {}",
            condition.len(),
            a.len()
        );

        // Verify condition values are only 0.0 or 1.0
        for (i, &c) in condition.iter().enumerate() {
            prop_assert!(
                c == 0.0 || c == 1.0,
                "Condition at index {} has value {}, expected 0.0 or 1.0",
                i, c
            );
        }

        // Step 2: Apply selection using the condition
        let output = selection.forward(&condition, &a, &b).unwrap();

        // Verify output length
        prop_assert_eq!(
            output.len(),
            a.len(),
            "Output length {} doesn't match input length {}",
            output.len(),
            a.len()
        );

        // Step 3: Verify composition produces correct elements
        // output[i] == a[i] if a[i] > b[i], else output[i] == b[i]
        for i in 0..output.len() {
            if a[i] > b[i] {
                prop_assert_eq!(
                    output[i], a[i],
                    "At index {}: a[i]={} > b[i]={}, expected output=a[i], got {}",
                    i, a[i], b[i], output[i]
                );
            } else {
                prop_assert_eq!(
                    output[i], b[i],
                    "At index {}: a[i]={} <= b[i]={}, expected output=b[i], got {}",
                    i, a[i], b[i], output[i]
                );
            }
        }

        // Additional check: the composition result equals element-wise max
        for i in 0..output.len() {
            let expected_max = if a[i] > b[i] { a[i] } else { b[i] };
            prop_assert_eq!(
                output[i], expected_max,
                "At index {}: expected element-wise max={}, got {}. a[i]={}, b[i]={}",
                i, expected_max, output[i], a[i], b[i]
            );
        }
    }
}
