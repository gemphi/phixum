//! Property-based tests for normalization and Gram matrix layers.
//!
//! Feature: phi-ml-apple-task-apis, Task 17.4: Write property tests for normalization and Gram matrix
//!
//! - Property 29: Instance Normalization Invariant - per-channel mean ~0, variance ~1
//! - Property 30: Gram Matrix Symmetry - G[i][j] == G[j][i] for all channel pairs
//!
//! **Validates: Requirements 18.4, 18.7**

#![cfg(feature = "training")]

use proptest::prelude::*;
use proptest::strategy::ValueTree;

use phi_oml::training::layers::{MLCGramMatrixLayer, MLCInstanceNormalizationLayer};

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate valid tensor shape parameters for normalization layers.
/// Returns (batch, channels, height, width) with constraints:
/// - channels >= 1
/// - spatial size >= 4 (height*width >= 4 ensures sufficient variance for normalization)
fn arb_norm_shape() -> impl Strategy<Value = (usize, usize, usize, usize)> {
    (
        1usize..=3,  // batch
        1usize..=8,  // channels
        2usize..=8,  // height
        2usize..=8,  // width
    )
}

/// Generate input data for instance normalization that has non-constant channels.
/// Each channel must have variance > 0 (not all values the same).
/// We generate values with a base offset per channel plus varying spatial values.
fn arb_norm_input(
    batch: usize,
    channels: usize,
    height: usize,
    width: usize,
) -> impl Strategy<Value = Vec<f64>> {
    let spatial_size = height * width;
    let total = batch * channels * spatial_size;

    // Generate values that ensure non-constant channels by using a range of values
    proptest::collection::vec(-10.0f64..10.0f64, total).prop_filter(
        "Each channel must have non-zero variance",
        move |data| {
            // Check that every channel in every batch has non-zero variance
            for b in 0..batch {
                for c in 0..channels {
                    let start = b * channels * spatial_size + c * spatial_size;
                    let end = start + spatial_size;
                    let channel_data = &data[start..end];
                    let mean: f64 =
                        channel_data.iter().sum::<f64>() / spatial_size as f64;
                    let variance: f64 = channel_data
                        .iter()
                        .map(|&x| (x - mean) * (x - mean))
                        .sum::<f64>()
                        / spatial_size as f64;
                    if variance < 1e-10 {
                        return false;
                    }
                }
            }
            true
        },
    )
}

/// Generate valid tensor shape parameters for Gram matrix layer.
/// Returns (batch, channels, height, width).
fn arb_gram_shape() -> impl Strategy<Value = (usize, usize, usize, usize)> {
    (
        1usize..=3,  // batch
        1usize..=6,  // channels
        1usize..=8,  // height
        1usize..=8,  // width
    )
}

/// Generate input data for Gram matrix (f32 values).
fn arb_gram_input(total: usize) -> impl Strategy<Value = Vec<f32>> {
    proptest::collection::vec(-5.0f32..5.0f32, total)
}

// ─── Property 29: Instance Normalization Invariant ──────────────────────────
// **Validates: Requirements 18.7**
//
// For all valid input tensors [batch, channels, height, width] with non-constant
// channels (variance > 0), instance normalization produces output where each
// channel has mean approximately 0 and variance approximately 1 (within tolerance).

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_instance_normalization_invariant(
        (batch, channels, height, width) in arb_norm_shape(),
    ) {
        let spatial_size = height * width;
        let total = batch * channels * spatial_size;

        // Generate non-constant input data with sufficient variance per channel.
        // We use a wide range of values scaled by spatial index to ensure each
        // channel has variance >> epsilon (1e-5).
        let input: Vec<f64> = (0..total)
            .map(|i| {
                let spatial_idx = i % spatial_size;
                // Scale by spatial_size to ensure large variance relative to epsilon
                (spatial_idx as f64) * 10.0 / (spatial_size as f64)
                    + ((i / spatial_size) as f64) * 3.0
                    - 50.0
            })
            .collect();

        // Verify precondition: each channel has variance >> epsilon
        let epsilon = 1e-5;
        for b in 0..batch {
            for c in 0..channels {
                let start = b * channels * spatial_size + c * spatial_size;
                let end = start + spatial_size;
                let channel_data = &input[start..end];
                let mean: f64 = channel_data.iter().sum::<f64>() / spatial_size as f64;
                let variance: f64 = channel_data
                    .iter()
                    .map(|&x| (x - mean) * (x - mean))
                    .sum::<f64>()
                    / spatial_size as f64;
                // Ensure variance is large enough that eps/var < tolerance
                prop_assume!(variance > 0.01);
            }
        }

        let layer = MLCInstanceNormalizationLayer::new(channels, epsilon).unwrap();
        let output = layer.forward(&input, (batch, channels, height, width)).unwrap();

        // Verify output length
        prop_assert_eq!(
            output.len(),
            total,
            "Output length {} doesn't match expected {}",
            output.len(),
            total
        );

        // Check per-channel mean ~0 and variance ~1.
        // The tolerance accounts for the epsilon effect: output variance = var/(var+eps),
        // which deviates from 1.0 by at most eps/var. With var > 0.01 and eps = 1e-5,
        // the deviation is at most 1e-3.
        let mean_tolerance = 1e-5;
        let var_tolerance = 1e-3;
        for b in 0..batch {
            for c in 0..channels {
                let start = b * channels * spatial_size + c * spatial_size;
                let end = start + spatial_size;
                let channel_output = &output[start..end];

                // Compute mean of normalized channel
                let mean: f64 =
                    channel_output.iter().sum::<f64>() / spatial_size as f64;
                prop_assert!(
                    mean.abs() < mean_tolerance,
                    "Instance norm output mean should be ~0, got {} for batch={}, channel={}, \
                     shape=({}, {}, {}, {})",
                    mean,
                    b,
                    c,
                    batch,
                    channels,
                    height,
                    width
                );

                // Compute variance of normalized channel
                let variance: f64 = channel_output
                    .iter()
                    .map(|&x| (x - mean) * (x - mean))
                    .sum::<f64>()
                    / spatial_size as f64;
                prop_assert!(
                    (variance - 1.0).abs() < var_tolerance,
                    "Instance norm output variance should be ~1, got {} for batch={}, channel={}, \
                     shape=({}, {}, {}, {})",
                    variance,
                    b,
                    c,
                    batch,
                    channels,
                    height,
                    width
                );
            }
        }
    }
}

// Additional test with random data to exercise the filter-based generator
proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_instance_normalization_invariant_random_data(
        (batch, channels, height, width) in (1usize..=2, 1usize..=4, 2usize..=6, 2usize..=6),
    ) {
        let spatial_size = height * width;

        // Use a strategy runner to generate random data with variance > 0
        let mut runner = proptest::test_runner::TestRunner::default();
        let input_strategy = arb_norm_input(batch, channels, height, width);
        let input = match input_strategy.new_tree(&mut runner) {
            Ok(tree) => tree.current(),
            Err(_) => return Ok(()), // Skip if we can't generate valid data
        };

        let layer = MLCInstanceNormalizationLayer::new(channels, 1e-5).unwrap();
        let output = layer.forward(&input, (batch, channels, height, width)).unwrap();

        let mean_tolerance = 1e-5;
        let var_tolerance = 1e-3;
        for b in 0..batch {
            for c in 0..channels {
                let start = b * channels * spatial_size + c * spatial_size;
                let end = start + spatial_size;
                let channel_output = &output[start..end];

                let mean: f64 =
                    channel_output.iter().sum::<f64>() / spatial_size as f64;
                prop_assert!(
                    mean.abs() < mean_tolerance,
                    "Random data: mean should be ~0, got {} for batch={}, channel={}",
                    mean,
                    b,
                    c
                );

                let variance: f64 = channel_output
                    .iter()
                    .map(|&x| (x - mean) * (x - mean))
                    .sum::<f64>()
                    / spatial_size as f64;
                prop_assert!(
                    (variance - 1.0).abs() < var_tolerance,
                    "Random data: variance should be ~1, got {} for batch={}, channel={}",
                    variance,
                    b,
                    c
                );
            }
        }
    }
}

// ─── Property 30: Gram Matrix Symmetry ──────────────────────────────────────
// **Validates: Requirements 18.4**
//
// For all valid input tensors [batch, channels, height, width], the Gram matrix
// output G satisfies G[i][j] == G[j][i] for all channel pairs i, j (within
// floating-point tolerance).

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_gram_matrix_symmetry(
        (batch, channels, height, width) in arb_gram_shape(),
    ) {
        let total = batch * channels * height * width;

        // Use a strategy runner to generate random f32 data
        let mut runner = proptest::test_runner::TestRunner::default();
        let input_strategy = arb_gram_input(total);
        let input = match input_strategy.new_tree(&mut runner) {
            Ok(tree) => tree.current(),
            Err(_) => return Ok(()),
        };

        let layer = MLCGramMatrixLayer::new();
        let output = layer.forward(&input, (batch, channels, height, width)).unwrap();

        // Output shape should be [batch, channels, channels]
        let expected_output_len = batch * channels * channels;
        prop_assert_eq!(
            output.len(),
            expected_output_len,
            "Gram matrix output length {} doesn't match expected {} for shape ({}, {}, {}, {})",
            output.len(),
            expected_output_len,
            batch,
            channels,
            height,
            width
        );

        // Check symmetry: G[b][i][j] == G[b][j][i] for all b, i, j
        let tolerance = 1e-5f32;
        for b in 0..batch {
            let batch_offset = b * channels * channels;
            for i in 0..channels {
                for j in i..channels {
                    let g_ij = output[batch_offset + i * channels + j];
                    let g_ji = output[batch_offset + j * channels + i];
                    prop_assert!(
                        (g_ij - g_ji).abs() < tolerance,
                        "Gram matrix not symmetric: G[{}][{}][{}] = {}, G[{}][{}][{}] = {}, \
                         diff = {}. Shape: ({}, {}, {}, {})",
                        b, i, j, g_ij,
                        b, j, i, g_ji,
                        (g_ij - g_ji).abs(),
                        batch, channels, height, width
                    );
                }
            }
        }
    }
}

// Additional Gram matrix test: verify output shape matches expected
proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_gram_matrix_output_shape(
        (batch, channels, height, width) in arb_gram_shape(),
    ) {
        let layer = MLCGramMatrixLayer::new();
        let (out_batch, out_rows, out_cols) = layer.output_shape((batch, channels, height, width));

        // Output shape should be [batch, channels, channels]
        prop_assert_eq!(
            out_batch, batch,
            "Gram matrix output batch {} doesn't match input batch {}",
            out_batch, batch
        );
        prop_assert_eq!(
            out_rows, channels,
            "Gram matrix output rows {} doesn't match channels {}",
            out_rows, channels
        );
        prop_assert_eq!(
            out_cols, channels,
            "Gram matrix output cols {} doesn't match channels {}",
            out_cols, channels
        );
    }
}
