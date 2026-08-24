//! Property-based tests for DataLoader batching completeness.
//!
//! **Validates: Requirements 9.6**
//!
//! Property 17: DataLoader Batching Completeness
//! - Generate dataset size N and batch size B
//! - Assert iterating all batches yields exactly ceil(N/B) batches
//! - Assert union of all batch elements contains every sample exactly once

#![cfg(feature = "training")]

use proptest::prelude::*;

use phi_ml::training::{DataLoader, InMemoryDataLoader, Tensor};

/// Strategy to generate a dataset size N in [1, 100] and batch size B in [1, 50].
fn dataset_params() -> impl Strategy<Value = (usize, usize)> {
    (1usize..=100, 1usize..=50)
}

proptest! {
    /// **Validates: Requirements 9.6**
    ///
    /// Property 17: DataLoader Batching Completeness
    ///
    /// For any dataset of size N and batch size B:
    /// 1. Iterating all batches yields exactly ceil(N/B) batches
    /// 2. The union of all batch elements contains every sample exactly once
    #[test]
    fn prop_dataloader_batching_completeness(
        (n, b) in dataset_params()
    ) {
        // Create input data where each sample is a unique float value (its index)
        let input_data: Vec<f32> = (0..n).map(|i| i as f32).collect();
        let target_data: Vec<f32> = (0..n).map(|i| (i as f32) * 10.0).collect();

        let inputs = Tensor::new(input_data.clone(), vec![n, 1]).unwrap();
        let targets = Tensor::new(target_data.clone(), vec![n, 1]).unwrap();

        let mut loader = InMemoryDataLoader::new(inputs, targets, b).unwrap();

        // Collect all batches
        let mut batch_count = 0usize;
        let mut all_inputs: Vec<f32> = Vec::with_capacity(n);
        let mut all_targets: Vec<f32> = Vec::with_capacity(n);

        while let Some(batch) = loader.next_batch() {
            batch_count += 1;
            all_inputs.extend_from_slice(batch.inputs.data());
            all_targets.extend_from_slice(batch.targets.data());
        }

        // Assert 1: total batches == ceil(N/B)
        let expected_batches = (n + b - 1) / b;
        prop_assert_eq!(
            batch_count,
            expected_batches,
            "Expected ceil({}/{}) = {} batches, got {}",
            n, b, expected_batches, batch_count
        );

        // Assert 2: union of all batch elements contains every sample exactly once
        // Since we haven't shuffled, the data should be in order
        prop_assert_eq!(
            all_inputs.len(),
            n,
            "Expected {} total input elements, got {}",
            n, all_inputs.len()
        );
        prop_assert_eq!(
            all_targets.len(),
            n,
            "Expected {} total target elements, got {}",
            n, all_targets.len()
        );

        // Verify all samples are present exactly once by sorting and comparing
        let mut sorted_inputs = all_inputs.clone();
        sorted_inputs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let expected_sorted: Vec<f32> = (0..n).map(|i| i as f32).collect();
        prop_assert_eq!(
            sorted_inputs,
            expected_sorted,
            "Not all input samples are present exactly once"
        );

        // Verify targets correspond correctly (each target = input * 10)
        for (input, target) in all_inputs.iter().zip(all_targets.iter()) {
            prop_assert!(
                (*target - *input * 10.0).abs() < 1e-6,
                "Target {} does not match expected {} for input {}",
                target, input * 10.0, input
            );
        }
    }

    /// **Validates: Requirements 9.6**
    ///
    /// Property 17 (shuffle variant): After shuffling, all samples are still
    /// present exactly once across all batches.
    #[test]
    fn prop_dataloader_batching_completeness_after_shuffle(
        (n, b) in dataset_params()
    ) {
        let input_data: Vec<f32> = (0..n).map(|i| i as f32).collect();
        let target_data: Vec<f32> = (0..n).map(|i| (i as f32) * 10.0).collect();

        let inputs = Tensor::new(input_data.clone(), vec![n, 1]).unwrap();
        let targets = Tensor::new(target_data.clone(), vec![n, 1]).unwrap();

        let mut loader = InMemoryDataLoader::new(inputs, targets, b).unwrap();

        // Shuffle the data
        loader.reset(true);

        // Collect all batches after shuffle
        let mut batch_count = 0usize;
        let mut all_inputs: Vec<f32> = Vec::with_capacity(n);
        let mut all_targets: Vec<f32> = Vec::with_capacity(n);

        while let Some(batch) = loader.next_batch() {
            batch_count += 1;
            all_inputs.extend_from_slice(batch.inputs.data());
            all_targets.extend_from_slice(batch.targets.data());
        }

        // Assert 1: total batches == ceil(N/B)
        let expected_batches = (n + b - 1) / b;
        prop_assert_eq!(
            batch_count,
            expected_batches,
            "Expected ceil({}/{}) = {} batches after shuffle, got {}",
            n, b, expected_batches, batch_count
        );

        // Assert 2: all samples present exactly once (order may differ due to shuffle)
        prop_assert_eq!(
            all_inputs.len(),
            n,
            "Expected {} total input elements after shuffle, got {}",
            n, all_inputs.len()
        );

        let mut sorted_inputs = all_inputs.clone();
        sorted_inputs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let expected_sorted: Vec<f32> = (0..n).map(|i| i as f32).collect();
        prop_assert_eq!(
            sorted_inputs,
            expected_sorted,
            "Not all input samples are present exactly once after shuffle"
        );

        // Verify input-target pairing is preserved (each target = input * 10)
        for (input, target) in all_inputs.iter().zip(all_targets.iter()) {
            prop_assert!(
                (*target - *input * 10.0).abs() < 1e-6,
                "Input-target pairing broken after shuffle: input={}, target={}",
                input, target
            );
        }
    }
}
