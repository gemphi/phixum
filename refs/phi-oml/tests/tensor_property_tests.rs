//! Property-based tests for Tensor algebraic invariants.
//!
//! Feature: phi-ml-coreml-parity, Property 16: Tensor Algebraic Invariants
//!
//! **Validates: Requirements 10.2, 10.3**

use phi_oml::compute::{ComputeDevice, Tensor};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a valid 2D tensor shape with dimensions in [1, 10].
fn arb_2d_shape() -> impl Strategy<Value = (usize, usize)> {
    (1usize..=10, 1usize..=10)
}

/// Generate a valid N-dimensional shape (2-4 dims, sizes 1-10 each).
fn arb_nd_shape() -> impl Strategy<Value = Vec<usize>> {
    prop::collection::vec(1usize..=10, 2..=4)
}

/// Generate f32 data for a given number of elements, bounded to avoid overflow.
fn arb_f32_data(numel: usize) -> impl Strategy<Value = Vec<f32>> {
    prop::collection::vec(-100.0f32..100.0f32, numel)
}

/// Generate a 2D f32 tensor with shape in [1..10] x [1..10].
fn arb_2d_tensor() -> impl Strategy<Value = Tensor> {
    arb_2d_shape().prop_flat_map(|(rows, cols)| {
        let numel = rows * cols;
        arb_f32_data(numel).prop_map(move |data| {
            Tensor::new_f32(data, vec![rows, cols], ComputeDevice::Cpu).unwrap()
        })
    })
}

/// Generate an N-dimensional f32 tensor with 2-4 dims, sizes 1-10 each.
fn arb_nd_tensor() -> impl Strategy<Value = Tensor> {
    arb_nd_shape().prop_flat_map(|shape| {
        let numel: usize = shape.iter().product();
        let shape_clone = shape.clone();
        arb_f32_data(numel).prop_map(move |data| {
            Tensor::new_f32(data, shape_clone.clone(), ComputeDevice::Cpu).unwrap()
        })
    })
}

/// Generate a pair of tensors with the same shape for commutativity testing.
fn arb_same_shape_tensor_pair() -> impl Strategy<Value = (Tensor, Tensor)> {
    arb_nd_shape().prop_flat_map(|shape| {
        let numel: usize = shape.iter().product();
        let shape_a = shape.clone();
        let shape_b = shape.clone();
        (arb_f32_data(numel), arb_f32_data(numel)).prop_map(move |(data_a, data_b)| {
            let a = Tensor::new_f32(data_a, shape_a.clone(), ComputeDevice::Cpu).unwrap();
            let b = Tensor::new_f32(data_b, shape_b.clone(), ComputeDevice::Cpu).unwrap();
            (a, b)
        })
    })
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 16: Tensor Algebraic Invariants
proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// Transpose is an involution: transpose(transpose(A, dim0, dim1), dim0, dim1) == A.
    /// For any 2D tensor, transposing axes (0,1) twice returns the original tensor.
    ///
    /// **Validates: Requirements 10.2, 10.3**
    #[test]
    fn prop_transpose_involution(tensor in arb_2d_tensor()) {
        let original_data = tensor.to_f32_vec();
        let original_shape = tensor.shape().to_vec();

        // Transpose twice should give back the original
        let transposed_once = tensor.transpose(0, 1).unwrap();
        let transposed_twice = transposed_once.transpose(0, 1).unwrap();

        prop_assert_eq!(
            transposed_twice.shape(),
            original_shape.as_slice(),
            "Double transpose should restore original shape: {:?} != {:?}",
            transposed_twice.shape(),
            original_shape
        );

        let result_data = transposed_twice.to_f32_vec();
        prop_assert_eq!(
            result_data.len(),
            original_data.len(),
            "Double transpose should preserve element count"
        );

        for (i, (a, b)) in original_data.iter().zip(result_data.iter()).enumerate() {
            prop_assert!(
                (a - b).abs() < 1e-6,
                "Element {} differs after double transpose: {} vs {}",
                i, a, b
            );
        }
    }

    /// Reshape preserves total element count and data ordering.
    /// For any tensor A with shape S, reshaping to a valid alternative shape S'
    /// (where product(S') == product(S)) preserves the underlying data in the same order.
    ///
    /// **Validates: Requirements 10.2, 10.3**
    #[test]
    fn prop_reshape_preserves_data(tensor in arb_nd_tensor()) {
        let original_data = tensor.to_f32_vec();
        let numel = tensor.numel();

        // Compute a valid alternative shape: flatten to 1D
        let reshaped_flat = tensor.reshape(vec![numel]).unwrap();

        prop_assert_eq!(
            reshaped_flat.numel(),
            numel,
            "Reshape to 1D should preserve element count"
        );

        let flat_data = reshaped_flat.to_f32_vec();
        prop_assert_eq!(
            flat_data.len(),
            original_data.len(),
            "Reshape should preserve data length"
        );

        for (i, (a, b)) in original_data.iter().zip(flat_data.iter()).enumerate() {
            prop_assert!(
                (a - b).abs() < 1e-6,
                "Element {} differs after reshape: {} vs {}",
                i, a, b
            );
        }

        // Also test reshaping back to original shape
        let original_shape = tensor.shape().to_vec();
        let reshaped_back = reshaped_flat.reshape(original_shape.clone()).unwrap();

        prop_assert_eq!(
            reshaped_back.shape(),
            original_shape.as_slice(),
            "Reshape back should restore original shape"
        );

        let back_data = reshaped_back.to_f32_vec();
        for (i, (a, b)) in original_data.iter().zip(back_data.iter()).enumerate() {
            prop_assert!(
                (a - b).abs() < 1e-6,
                "Element {} differs after reshape round-trip: {} vs {}",
                i, a, b
            );
        }
    }

    /// Addition is commutative: add(A, B) == add(B, A) for tensors with matching shapes.
    ///
    /// **Validates: Requirements 10.2, 10.3**
    #[test]
    fn prop_add_commutativity((a, b) in arb_same_shape_tensor_pair()) {
        let ab = a.add(&b).unwrap();
        let ba = b.add(&a).unwrap();

        prop_assert_eq!(
            ab.shape(),
            ba.shape(),
            "add(A,B) and add(B,A) should have same shape"
        );

        let ab_data = ab.to_f32_vec();
        let ba_data = ba.to_f32_vec();

        prop_assert_eq!(
            ab_data.len(),
            ba_data.len(),
            "add(A,B) and add(B,A) should have same element count"
        );

        for (i, (x, y)) in ab_data.iter().zip(ba_data.iter()).enumerate() {
            prop_assert!(
                (x - y).abs() < 1e-6,
                "Element {} differs: add(A,B)[{}] = {} but add(B,A)[{}] = {}",
                i, i, x, i, y
            );
        }
    }
}
