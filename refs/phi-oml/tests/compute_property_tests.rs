//! Property-based tests for Tensor algebraic invariants.
//!
//! Feature: phi-ml-coreml-parity, Property 16: Tensor Algebraic Invariants
//!
//! **Validates: Requirements 10.2, 10.3**

use phi_ml::compute::{ComputeDevice, Tensor};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a valid 2D tensor shape (rows in 1..10, cols in 1..10).
fn arb_2d_shape() -> impl Strategy<Value = (usize, usize)> {
    (1usize..10, 1usize..10)
}

/// Generate a Vec<f32> of the given length with bounded values.
fn arb_f32_vec(len: usize) -> impl Strategy<Value = Vec<f32>> {
    proptest::collection::vec(-100.0f32..100.0f32, len..=len)
}

/// Generate a 2D f32 tensor with shape (rows, cols) on CPU.
fn arb_2d_tensor() -> impl Strategy<Value = Tensor> {
    arb_2d_shape().prop_flat_map(|(rows, cols)| {
        arb_f32_vec(rows * cols).prop_map(move |data| {
            Tensor::new_f32(data, vec![rows, cols], ComputeDevice::Cpu).unwrap()
        })
    })
}

/// Generate two 2D tensors with the same shape for commutativity tests.
fn arb_same_shape_tensor_pair() -> impl Strategy<Value = (Tensor, Tensor)> {
    arb_2d_shape().prop_flat_map(|(rows, cols)| {
        let len = rows * cols;
        (arb_f32_vec(len), arb_f32_vec(len)).prop_map(move |(data_a, data_b)| {
            let a = Tensor::new_f32(data_a, vec![rows, cols], ComputeDevice::Cpu).unwrap();
            let b = Tensor::new_f32(data_b, vec![rows, cols], ComputeDevice::Cpu).unwrap();
            (a, b)
        })
    })
}

/// Generate a flat data vec and two compatible shapes with the same total elements.
/// Used for reshape preservation tests.
fn arb_reshape_pair() -> impl Strategy<Value = (Vec<f32>, Vec<usize>, Vec<usize>)> {
    // Generate total element count as product of two dimensions
    (1usize..10, 1usize..10).prop_flat_map(|(d0, d1)| {
        let total = d0 * d1;
        // Generate a second compatible shape: find all factor pairs of total
        // Use a simple approach: reshape from (d0, d1) to (1, total) or (total, 1) or (d1, d0)
        let shape1 = vec![d0, d1];
        let shape2 = vec![d1, d0]; // Always valid since same total
        arb_f32_vec(total).prop_map(move |data| (data, shape1.clone(), shape2.clone()))
    })
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 16: Tensor Algebraic Invariants
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// Transpose is an involution: transpose(transpose(A)) == A.
    /// For a 2D tensor, transposing dimensions (0, 1) twice returns the original.
    ///
    /// **Validates: Requirements 10.2, 10.3**
    #[test]
    fn prop_transpose_involution(tensor in arb_2d_tensor()) {
        let transposed_once = tensor.transpose(0, 1).unwrap();
        let transposed_twice = transposed_once.transpose(0, 1).unwrap();

        // Shape must match original
        prop_assert_eq!(transposed_twice.shape(), tensor.shape(),
            "Double transpose shape mismatch: {:?} vs {:?}",
            transposed_twice.shape(), tensor.shape());

        // Data must match original
        let original_data = tensor.to_f32_vec();
        let result_data = transposed_twice.to_f32_vec();
        prop_assert_eq!(original_data.len(), result_data.len(),
            "Data length mismatch after double transpose");

        for (i, (orig, res)) in original_data.iter().zip(result_data.iter()).enumerate() {
            prop_assert!(
                (orig - res).abs() < 1e-6,
                "Element {} differs after double transpose: {} vs {}",
                i, orig, res
            );
        }
    }

    /// Reshape preserves total element count and data ordering.
    /// reshape(A, S) must have the same number of elements and the same
    /// underlying data in the same order.
    ///
    /// **Validates: Requirements 10.2, 10.3**
    #[test]
    fn prop_reshape_preserves_data(
        (data, shape1, shape2) in arb_reshape_pair()
    ) {
        let tensor = Tensor::new_f32(data.clone(), shape1.clone(), ComputeDevice::Cpu).unwrap();
        let reshaped = tensor.reshape(shape2.clone()).unwrap();

        // Total element count must be preserved
        prop_assert_eq!(tensor.numel(), reshaped.numel(),
            "Reshape changed element count: {} -> {}",
            tensor.numel(), reshaped.numel());

        // Shape must match the target shape
        prop_assert_eq!(reshaped.shape(), shape2.as_slice(),
            "Reshaped tensor has wrong shape: {:?} vs {:?}",
            reshaped.shape(), shape2);

        // Data ordering must be preserved (flat data is identical)
        let original_data = tensor.to_f32_vec();
        let reshaped_data = reshaped.to_f32_vec();
        for (i, (orig, res)) in original_data.iter().zip(reshaped_data.iter()).enumerate() {
            prop_assert!(
                (orig - res).abs() < 1e-6,
                "Element {} differs after reshape: {} vs {}",
                i, orig, res
            );
        }
    }

    /// Addition is commutative: add(A, B) == add(B, A) for matching shapes.
    ///
    /// **Validates: Requirements 10.2, 10.3**
    #[test]
    fn prop_add_commutativity((a, b) in arb_same_shape_tensor_pair()) {
        let ab = a.add(&b).unwrap();
        let ba = b.add(&a).unwrap();

        // Shapes must match
        prop_assert_eq!(ab.shape(), ba.shape(),
            "add(A,B) and add(B,A) have different shapes: {:?} vs {:?}",
            ab.shape(), ba.shape());

        // Data must be element-wise equal
        let ab_data = ab.to_f32_vec();
        let ba_data = ba.to_f32_vec();
        for (i, (x, y)) in ab_data.iter().zip(ba_data.iter()).enumerate() {
            prop_assert!(
                (x - y).abs() < 1e-6,
                "Element {} differs: add(A,B)[{}] = {} but add(B,A)[{}] = {}",
                i, i, x, i, y
            );
        }
    }
}
