//! Property-based tests for MLCompute pooling and upsampling layers.
//!
//! Feature: phi-ml-apple-task-apis
//! - Property 24: Pooling Output Dimension Formula
//! - Property 25: Upsample Output Dimensions
//! - Property 26: Pooling-Upsample Shape Round-Trip
//!
//! **Validates: Requirements 16.3, 16.4, 16.6, 16.7**

#![cfg(feature = "training")]

use proptest::prelude::*;

use phi_oml::training::{MLCPoolingDescriptor, MLCPoolingLayer, MLCUpsampleLayer, PoolingType, UpsampleMode};

/// Strategy for generating a valid pooling type.
fn pooling_type_strategy() -> impl Strategy<Value = PoolingType> {
    prop_oneof![
        Just(PoolingType::Max),
        Just(PoolingType::Average),
        Just(PoolingType::L2),
    ]
}

/// Strategy for generating a valid upsample mode.
fn upsample_mode_strategy() -> impl Strategy<Value = UpsampleMode> {
    prop_oneof![
        Just(UpsampleMode::NearestNeighbor),
        Just(UpsampleMode::Bilinear),
    ]
}

/// Strategy for generating valid pooling configurations and input shapes.
///
/// Constraints:
/// - kernel_size >= 1
/// - stride >= 1
/// - input spatial dims must be large enough that output dims >= 1
/// - input_size + 2*padding >= kernel_size (so output >= 1)
fn pooling_config_and_shape() -> impl Strategy<Value = (MLCPoolingDescriptor, (usize, usize, usize, usize))> {
    // Generate kernel, stride, padding, then constrain input size
    (1usize..=5, 1usize..=5, 1usize..=3, 1usize..=3, 0usize..=2, 0usize..=2, pooling_type_strategy())
        .prop_flat_map(|(kernel_h, kernel_w, stride_h, stride_w, pad_h, pad_w, pooling_type)| {
            // Minimum input size: input + 2*padding >= kernel
            // => input >= kernel - 2*padding (but at least 1)
            let min_h = if kernel_h > 2 * pad_h { kernel_h - 2 * pad_h } else { 1 };
            let min_w = if kernel_w > 2 * pad_w { kernel_w - 2 * pad_w } else { 1 };

            let max_h = min_h + 15; // keep sizes manageable
            let max_w = min_w + 15;

            (
                Just(kernel_h), Just(kernel_w),
                Just(stride_h), Just(stride_w),
                Just(pad_h), Just(pad_w),
                Just(pooling_type),
                1usize..=3, // batch
                1usize..=4, // channels
                min_h..=max_h, // height
                min_w..=max_w, // width
            )
        })
        .prop_map(|(kernel_h, kernel_w, stride_h, stride_w, pad_h, pad_w, pooling_type, batch, channels, height, width)| {
            let descriptor = MLCPoolingDescriptor {
                kernel_size: (kernel_h, kernel_w),
                stride: (stride_h, stride_w),
                padding: (pad_h, pad_w),
                pooling_type,
            };
            (descriptor, (batch, channels, height, width))
        })
}

/// Strategy for generating valid upsample configurations and input shapes.
fn upsample_config_and_shape() -> impl Strategy<Value = (UpsampleMode, usize, (usize, usize, usize, usize))> {
    (
        upsample_mode_strategy(),
        1usize..=4, // scale_factor
        1usize..=3, // batch
        1usize..=4, // channels
        1usize..=16, // height
        1usize..=16, // width
    )
        .prop_map(|(mode, scale_factor, batch, channels, height, width)| {
            (mode, scale_factor, (batch, channels, height, width))
        })
}

/// Strategy for generating a pooling-upsample round-trip configuration.
///
/// For the round-trip to work, we need kernel = stride = scale_factor and padding = 0.
/// This ensures pooling reduces spatial dims by exactly scale_factor, and upsampling
/// restores them.
fn round_trip_config_and_shape() -> impl Strategy<Value = (usize, PoolingType, UpsampleMode, (usize, usize, usize, usize))> {
    (
        1usize..=4, // scale_factor (= kernel = stride)
        pooling_type_strategy(),
        upsample_mode_strategy(),
        1usize..=3, // batch
        1usize..=4, // channels
        1usize..=4, // base spatial size (will be multiplied by scale_factor)
        1usize..=4, // base spatial size (will be multiplied by scale_factor)
    )
        .prop_map(|(scale_factor, pooling_type, upsample_mode, batch, channels, base_h, base_w)| {
            // Input spatial dims must be divisible by scale_factor for exact pooling
            let height = base_h * scale_factor;
            let width = base_w * scale_factor;
            (scale_factor, pooling_type, upsample_mode, (batch, channels, height, width))
        })
}

proptest! {
    /// Property 24: Pooling Output Dimension Formula
    ///
    /// For any valid input shape and pooling configuration, the output spatial dimensions
    /// SHALL match the formula: floor((input_size + 2*padding - kernel_size) / stride) + 1
    ///
    /// **Validates: Requirements 16.4**
    #[test]
    fn prop_pooling_output_dimension_formula(
        (descriptor, input_shape) in pooling_config_and_shape()
    ) {
        let desc: MLCPoolingDescriptor = descriptor;
        let layer = MLCPoolingLayer::new(desc.clone());

        let (batch, channels, height, width) = input_shape;
        let (kernel_h, kernel_w) = desc.kernel_size;
        let (stride_h, stride_w) = desc.stride;
        let (pad_h, pad_w) = desc.padding;

        // Expected output dimensions from the formula
        let expected_out_h = (height + 2 * pad_h - kernel_h) / stride_h + 1;
        let expected_out_w = (width + 2 * pad_w - kernel_w) / stride_w + 1;

        // Get actual output shape from the layer
        let (out_batch, out_channels, out_h, out_w) = layer.output_shape(input_shape);

        // Batch and channels are preserved
        prop_assert_eq!(out_batch, batch, "Batch dimension should be preserved");
        prop_assert_eq!(out_channels, channels, "Channel dimension should be preserved");

        // Spatial dimensions match the formula
        prop_assert_eq!(
            out_h, expected_out_h,
            "Output height {} doesn't match formula result {} for input_h={}, kernel_h={}, stride_h={}, pad_h={}",
            out_h, expected_out_h, height, kernel_h, stride_h, pad_h
        );
        prop_assert_eq!(
            out_w, expected_out_w,
            "Output width {} doesn't match formula result {} for input_w={}, kernel_w={}, stride_w={}, pad_w={}",
            out_w, expected_out_w, width, kernel_w, stride_w, pad_w
        );

        // Also verify forward pass produces output of the correct length
        let input_data: Vec<f64> = vec![1.0; batch * channels * height * width];
        let output = layer.forward(&input_data, input_shape).unwrap();
        let expected_len = out_batch * out_channels * out_h * out_w;
        prop_assert_eq!(
            output.len(), expected_len,
            "Forward pass output length {} doesn't match expected {} from output shape {:?}",
            output.len(), expected_len, (out_batch, out_channels, out_h, out_w)
        );
    }

    /// Property 25: Upsample Output Dimensions
    ///
    /// For any valid input shape and scale factor, the output spatial dimensions
    /// SHALL equal input spatial dimensions multiplied by scale_factor.
    ///
    /// **Validates: Requirements 16.3, 16.6**
    #[test]
    fn prop_upsample_output_dimensions(
        (mode, scale_factor, input_shape) in upsample_config_and_shape()
    ) {
        let layer = MLCUpsampleLayer::new(mode, scale_factor).unwrap();

        let (batch, channels, height, width) = input_shape;

        // Expected output dimensions
        let expected_out_h = height * scale_factor;
        let expected_out_w = width * scale_factor;

        // Get actual output shape from the layer
        let (out_batch, out_channels, out_h, out_w) = layer.output_shape(input_shape);

        // Batch and channels are preserved
        prop_assert_eq!(out_batch, batch, "Batch dimension should be preserved");
        prop_assert_eq!(out_channels, channels, "Channel dimension should be preserved");

        // Spatial dimensions = input * scale_factor
        prop_assert_eq!(
            out_h, expected_out_h,
            "Output height {} doesn't match input_h * scale_factor = {} * {} = {}",
            out_h, height, scale_factor, expected_out_h
        );
        prop_assert_eq!(
            out_w, expected_out_w,
            "Output width {} doesn't match input_w * scale_factor = {} * {} = {}",
            out_w, width, scale_factor, expected_out_w
        );

        // Also verify forward pass produces output of the correct length
        let input_data: Vec<f64> = vec![1.0; batch * channels * height * width];
        let output = layer.forward(&input_data, input_shape).unwrap();
        let expected_len = out_batch * out_channels * out_h * out_w;
        prop_assert_eq!(
            output.len(), expected_len,
            "Forward pass output length {} doesn't match expected {} from output shape {:?}",
            output.len(), expected_len, (out_batch, out_channels, out_h, out_w)
        );
    }

    /// Property 26: Pooling-Upsample Shape Round-Trip
    ///
    /// For any valid input tensor, applying pooling with kernel=stride=scale_factor and
    /// padding=0, then upsampling with the same scale_factor, SHALL produce an output
    /// tensor with spatial dimensions equal to the original input dimensions.
    ///
    /// **Validates: Requirements 16.7**
    #[test]
    fn prop_pooling_upsample_shape_round_trip(
        (scale_factor, pooling_type, upsample_mode, input_shape) in round_trip_config_and_shape()
    ) {
        let (batch, channels, height, width) = input_shape;

        // Create pooling layer with kernel = stride = scale_factor, padding = 0
        let pool_descriptor = MLCPoolingDescriptor {
            kernel_size: (scale_factor, scale_factor),
            stride: (scale_factor, scale_factor),
            padding: (0, 0),
            pooling_type,
        };
        let pool_layer = MLCPoolingLayer::new(pool_descriptor);

        // Create upsample layer with the same scale_factor
        let upsample_layer = MLCUpsampleLayer::new(upsample_mode, scale_factor).unwrap();

        // Generate input data
        let input_data: Vec<f64> = (0..(batch * channels * height * width))
            .map(|i| (i as f64) * 0.1 + 1.0)
            .collect();

        // Forward through pooling
        let pooled = pool_layer.forward(&input_data, input_shape).unwrap();
        let pooled_shape = pool_layer.output_shape(input_shape);

        // Forward through upsampling
        let upsampled = upsample_layer.forward(&pooled, pooled_shape).unwrap();
        let upsampled_shape = upsample_layer.output_shape(pooled_shape);

        // Verify spatial dimensions are restored
        prop_assert_eq!(
            upsampled_shape.0, batch,
            "Batch dimension should be preserved after round-trip"
        );
        prop_assert_eq!(
            upsampled_shape.1, channels,
            "Channel dimension should be preserved after round-trip"
        );
        prop_assert_eq!(
            upsampled_shape.2, height,
            "Height should be restored after pool(k={}) then upsample(s={}): got {} expected {}",
            scale_factor, scale_factor, upsampled_shape.2, height
        );
        prop_assert_eq!(
            upsampled_shape.3, width,
            "Width should be restored after pool(k={}) then upsample(s={}): got {} expected {}",
            scale_factor, scale_factor, upsampled_shape.3, width
        );

        // Verify the actual output data length matches
        let expected_len = batch * channels * height * width;
        prop_assert_eq!(
            upsampled.len(), expected_len,
            "Round-trip output length {} doesn't match original input length {}",
            upsampled.len(), expected_len
        );
    }
}


// ─── Tensor Manipulation Layer Property Tests ───────────────────────────────
//
// Property 27: Split-Concatenate Round-Trip
// Property 28: Concatenation Axis Size
//
// **Validates: Requirements 17.1, 17.8**

use phi_oml::training::layers::{MLCConcatenationLayer, MLCSplitLayer};

/// Strategy for generating a valid tensor shape (1-4 dimensions, each 1-8)
/// along with a valid axis and a valid num_splits that evenly divides the axis size.
///
/// Returns (data, shape, axis, num_splits).
fn split_concat_round_trip_strategy() -> impl Strategy<Value = (Vec<f64>, Vec<usize>, usize, usize)> {
    // Generate ndim first, then shape, then pick axis and num_splits
    (1usize..=4).prop_flat_map(|ndim| {
        // Generate shape with each dim in [2, 8] to ensure splittable
        proptest::collection::vec(2usize..=8, ndim)
    }).prop_flat_map(|shape| {
        let ndim = shape.len();
        (Just(shape.clone()), 0..ndim).prop_flat_map(move |(shape, axis)| {
            let axis_size = shape[axis];
            // Find valid divisors of axis_size (> 1 to actually split)
            let divisors: Vec<usize> = (1..=axis_size)
                .filter(|d| axis_size % d == 0)
                .collect();
            let shape_clone2 = shape.clone();
            (Just(shape_clone2), Just(axis), proptest::sample::select(divisors))
        })
    }).prop_flat_map(|(shape, axis, num_splits)| {
        let total_elements: usize = shape.iter().product();
        let shape_clone = shape.clone();
        (
            proptest::collection::vec(proptest::num::f64::NORMAL, total_elements),
            Just(shape_clone),
            Just(axis),
            Just(num_splits),
        )
    })
}

/// Helper: a simpler strategy that avoids complex nested flat_maps for concatenation.
/// Generates 2-4 tensors of 2D shape with matching first dim but varying second dim,
/// concatenated along axis 1.
fn simple_concat_strategy() -> impl Strategy<Value = (Vec<(Vec<f64>, Vec<usize>)>, usize)> {
    (
        2usize..=4,   // num_tensors
        1usize..=6,   // rows (shared)
        1usize..=3,   // ndim choice: 2 or 3
    ).prop_flat_map(|(num_tensors, rows, ndim_choice)| {
        let ndim = if ndim_choice <= 2 { 2 } else { 3 };
        (
            Just(num_tensors),
            Just(rows),
            Just(ndim),
            proptest::collection::vec(1usize..=6, num_tensors), // axis sizes for each tensor
            if ndim == 3 { 1usize..=4 } else { 1usize..=1 },   // extra dim if 3D
        )
    }).prop_flat_map(|(_num_tensors, rows, ndim, axis_sizes, extra_dim)| {
        // Build shapes: for 2D [rows, axis_size], for 3D [rows, axis_size, extra_dim]
        // Concatenate along axis 1 (the varying axis)
        let axis = 1usize;
        let shapes: Vec<Vec<usize>> = axis_sizes.iter().map(|&ax_size| {
            if ndim == 2 {
                vec![rows, ax_size]
            } else {
                vec![rows, ax_size, extra_dim]
            }
        }).collect();

        let tensor_strategies: Vec<_> = shapes.iter().map(|shape| {
            let total: usize = shape.iter().product();
            let shape_clone = shape.clone();
            proptest::collection::vec(proptest::num::f64::NORMAL, total)
                .prop_map(move |data| (data, shape_clone.clone()))
        }).collect();

        (tensor_strategies.into_iter().collect::<Vec<_>>(), Just(axis))
    })
}

proptest! {
    /// Property 27: Split-Concatenate Round-Trip
    ///
    /// For any valid input tensor, splitting along an axis into N equal parts and then
    /// concatenating those parts back along the same axis SHALL produce a tensor
    /// identical to the original input.
    ///
    /// **Validates: Requirements 17.8**
    #[test]
    fn prop_split_concatenate_round_trip(
        (data, shape, axis, num_splits) in split_concat_round_trip_strategy()
    ) {
        // Split the tensor
        let splits = MLCSplitLayer::split(&data, &shape, axis, num_splits).unwrap();

        // Verify we got the expected number of splits
        prop_assert_eq!(splits.len(), num_splits);

        // Concatenate the splits back together
        let split_refs: Vec<&[f64]> = splits.iter().map(|(d, _): &(Vec<f64>, Vec<usize>)| d.as_slice()).collect();
        let split_shapes: Vec<Vec<usize>> = splits.iter().map(|(_, s): &(Vec<f64>, Vec<usize>)| s.clone()).collect();

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &split_refs, &split_shapes, axis,
        ).unwrap();

        // Output shape must match original shape
        prop_assert_eq!(
            &out_shape, &shape,
            "Round-trip shape mismatch: split into {} parts along axis {} then concat. \
             Original shape: {:?}, got: {:?}",
            num_splits, axis, shape, out_shape
        );

        // Output data must match original data exactly
        prop_assert_eq!(
            output.len() as u64, data.len() as u64,
            "Round-trip data length mismatch"
        );
        for (i, (got, expected)) in output.iter().zip(data.iter()).enumerate() {
            prop_assert!(
                (got - expected).abs() < 1e-10,
                "Round-trip data mismatch at index {}: got {}, expected {}",
                i, got, expected
            );
        }
    }

    /// Property 28: Concatenation Axis Size
    ///
    /// When concatenating multiple tensors along a specified axis, the output tensor's
    /// size along that axis SHALL equal the sum of all input tensors' sizes along that axis.
    ///
    /// **Validates: Requirements 17.1**
    #[test]
    fn prop_concatenation_axis_size(
        (tensors, axis) in simple_concat_strategy()
    ) {
        // Compute expected axis size = sum of input axis sizes
        let expected_axis_size: usize = tensors.iter()
            .map(|(_, shape)| shape[axis])
            .sum();

        // Perform concatenation
        let input_refs: Vec<&[f64]> = tensors.iter().map(|(d, _)| d.as_slice()).collect();
        let input_shapes: Vec<Vec<usize>> = tensors.iter().map(|(_, s)| s.clone()).collect();

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &input_refs, &input_shapes, axis,
        ).unwrap();

        // Verify the output axis size equals the sum of input axis sizes
        prop_assert_eq!(
            out_shape[axis], expected_axis_size,
            "Concatenation axis size mismatch: expected sum of input axis sizes = {}, got {}. \
             Input axis sizes: {:?}",
            expected_axis_size, out_shape[axis],
            tensors.iter().map(|(_, s)| s[axis]).collect::<Vec<_>>()
        );

        // Verify non-concatenation axes are preserved
        let reference_shape = &tensors[0].1;
        for (dim, &size) in out_shape.iter().enumerate() {
            if dim != axis {
                prop_assert_eq!(
                    size, reference_shape[dim],
                    "Non-concatenation axis {} should be preserved: expected {}, got {}",
                    dim, reference_shape[dim], size
                );
            }
        }

        // Verify total element count is correct
        let expected_total: usize = tensors.iter()
            .map(|(d, _): &(Vec<f64>, Vec<usize>)| d.len())
            .sum();
        prop_assert_eq!(
            output.len() as u64, expected_total as u64,
            "Total element count mismatch: expected {}, got {}",
            expected_total, output.len()
        );
    }
}
