//! Property-based tests for the AugmentationPipeline.
//!
//! Feature: phi-ml-apple-task-apis, Task 21.3: Write property tests for augmentation pipeline
//!
//! **Validates: Requirements 22.4, 22.6, 22.7**

#![cfg(feature = "tabular")]

use phi_oml::pipeline::{AugmentTensor, AugmentTransform, AugmentationPipeline};
use phi_oml::pipeline::TransformerProtocol;
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a valid channel count (1-4 channels).
fn arb_channels() -> impl Strategy<Value = usize> {
    1usize..=4
}

/// Generate valid spatial dimensions (2-16 for height/width to keep tests fast).
fn arb_spatial_dim() -> impl Strategy<Value = usize> {
    2usize..=16
}

/// Generate a valid CHW tensor with finite values.
fn arb_chw_tensor() -> impl Strategy<Value = AugmentTensor> {
    (arb_channels(), arb_spatial_dim(), arb_spatial_dim()).prop_flat_map(|(c, h, w)| {
        let len = c * h * w;
        let shape = vec![c, h, w];
        proptest::collection::vec(-100.0f32..100.0f32, len).prop_map(move |data| {
            AugmentTensor::new(data, shape.clone()).unwrap()
        })
    })
}

/// Generate a single augmentation transform with valid parameters.
fn arb_transform() -> impl Strategy<Value = AugmentTransform> {
    prop_oneof![
        // RandomCrop: target dimensions between 1 and 20
        (1usize..=20, 1usize..=20).prop_map(|(h, w)| AugmentTransform::RandomCrop {
            target_height: h,
            target_width: w,
        }),
        // RandomHorizontalFlip: probability in [0, 1]
        (0.0f64..=1.0).prop_map(|p| AugmentTransform::RandomHorizontalFlip { probability: p }),
        // RandomRotation: max angle between 0 and 45 degrees
        (0.0f64..=45.0).prop_map(|a| AugmentTransform::RandomRotation { max_angle_degrees: a }),
        // GaussianBlur: kernel size 1-7 (odd), sigma 0.1-3.0
        (0usize..=3, 0.1f64..=3.0).prop_map(|(k, sigma)| AugmentTransform::GaussianBlur {
            kernel_size: k * 2 + 1, // ensure odd
            sigma,
        }),
        // ColorJitter: ranges in [0, 0.5]
        (0.0f64..=0.5, 0.0f64..=0.5, 0.0f64..=0.5).prop_map(|(b, c, s)| {
            AugmentTransform::ColorJitter {
                brightness: b,
                contrast: c,
                saturation: s,
            }
        }),
        // RandomScale: min_scale in [0.5, 1.0], max_scale in [1.0, 2.0]
        (0.5f64..=1.0, 1.0f64..=2.0).prop_map(|(min_s, max_s)| {
            AugmentTransform::RandomScale {
                min_scale: min_s,
                max_scale: max_s,
            }
        }),
    ]
}

/// Generate a pipeline of 0-4 transforms (any kind).
fn arb_transform_list() -> impl Strategy<Value = Vec<AugmentTransform>> {
    proptest::collection::vec(arb_transform(), 0..=4)
}

/// Generate a random seed.
fn arb_seed() -> impl Strategy<Value = u64> {
    any::<u64>()
}

// ─── Property 35: Augmentation Channel Preservation ─────────────────────────
// **Validates: Requirements 22.4**
//
// For all valid CHW input tensors and any combination of augmentation transforms,
// the output tensor has the same channel count as the input (shape[0] is preserved).

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_augmentation_channel_preservation(
        tensor in arb_chw_tensor(),
        transforms in arb_transform_list(),
        seed in arb_seed(),
    ) {
        let input_channels = tensor.shape()[0];

        let pipeline = AugmentationPipeline::new(transforms).with_seed(seed);
        let output = pipeline.transform(tensor).unwrap();

        prop_assert_eq!(
            output.shape()[0],
            input_channels,
            "Channel count changed: input had {} channels but output has {}",
            input_channels,
            output.shape()[0]
        );
    }
}

// ─── Property 36: Augmentation Finite Output ────────────────────────────────
// **Validates: Requirements 22.6**
//
// For all valid CHW input tensors with finite values and any combination of
// augmentation transforms, all output values are finite (no NaN or Inf).

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_augmentation_finite_output(
        tensor in arb_chw_tensor(),
        transforms in arb_transform_list(),
        seed in arb_seed(),
    ) {
        // Input is guaranteed finite by our generator (range -100..100)
        let pipeline = AugmentationPipeline::new(transforms).with_seed(seed);
        let output = pipeline.transform(tensor).unwrap();

        for (i, val) in output.data().iter().enumerate() {
            prop_assert!(
                val.is_finite(),
                "Output value at index {} is not finite: {}",
                i,
                val
            );
        }
    }
}

// ─── Property 37: Augmentation Reproducibility ──────────────────────────────
// **Validates: Requirements 22.7**
//
// For all valid CHW input tensors and any augmentation pipeline with a fixed seed,
// applying the pipeline twice to the same input produces identical outputs.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_augmentation_reproducibility(
        tensor in arb_chw_tensor(),
        transforms in arb_transform_list(),
        seed in arb_seed(),
    ) {
        let pipeline = AugmentationPipeline::new(transforms).with_seed(seed);

        let output1 = pipeline.transform(tensor.clone()).unwrap();
        let output2 = pipeline.transform(tensor).unwrap();

        prop_assert_eq!(
            output1.shape(),
            output2.shape(),
            "Shapes differ between runs: {:?} vs {:?}",
            output1.shape(),
            output2.shape()
        );

        prop_assert_eq!(
            output1.data(),
            output2.data(),
            "Data differs between runs with same seed"
        );
    }
}
