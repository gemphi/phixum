//! Property-based tests for VNGenerateImageFeaturePrintRequest identity.
//!
//! Feature: phi-ml-apple-task-apis, Task 13.5: Write property test for feature print identity
//!
//! **Validates: Requirements 15.6**

#![cfg(feature = "vision")]

use phi_oml::vision::pipeline::{
    ImageTensor, ObservationPayload, VNRequest, VNRequestHandler,
};
use phi_oml::vision::pipeline::requests::VNGenerateImageFeaturePrintRequest;
use phi_oml::vision::pipeline::requests::feature_print::cosine_similarity;
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate valid spatial dimensions for images (height, width).
/// Constrained to reasonable sizes for test performance.
fn arb_spatial_dims() -> impl Strategy<Value = (usize, usize)> {
    (4usize..=64, 4usize..=64)
}

/// Generate pixel values in [0.0, 1.0] for image data.
fn arb_pixel_value() -> impl Strategy<Value = f32> {
    0.0f32..=1.0f32
}

/// Generate a valid RGB image tensor with arbitrary dimensions and pixel values.
fn arb_rgb_image() -> impl Strategy<Value = (ImageTensor, usize, usize)> {
    arb_spatial_dims().prop_flat_map(|(height, width)| {
        let len = 3 * height * width;
        proptest::collection::vec(arb_pixel_value(), len).prop_map(move |data| {
            let img = ImageTensor::new(data, vec![3, height, width]).unwrap();
            (img, height, width)
        })
    })
}

// ─── Property 23: Feature Print Identical Image Similarity ──────────────────
// **Validates: Requirements 15.6**
//
// For ALL valid images, extracting the feature print twice from the same image
// data produces embeddings with cosine similarity of 1.0 (within tolerance 1e-5).
// This verifies that the feature extraction is deterministic and that identical
// inputs always map to identical embeddings.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_feature_print_identical_image_similarity(
        (image, height, width) in arb_rgb_image(),
    ) {
        // Clone the image data to create a second identical image.
        let image_data = image.data().to_vec();
        let image_shape = image.shape().to_vec();
        let image2 = ImageTensor::new(image_data, image_shape).unwrap();

        // Create two separate handlers with identical images.
        let handler1 = VNRequestHandler::new(image).unwrap();
        let handler2 = VNRequestHandler::new(image2).unwrap();

        // Execute feature print extraction on both.
        let mut req1 = VNGenerateImageFeaturePrintRequest::new();
        let mut req2 = VNGenerateImageFeaturePrintRequest::new();

        req1.execute(&handler1).unwrap();
        req2.execute(&handler2).unwrap();

        // Both should produce exactly one observation.
        prop_assert_eq!(
            req1.results().len(),
            1,
            "First request should produce exactly 1 observation, got {}",
            req1.results().len()
        );
        prop_assert_eq!(
            req2.results().len(),
            1,
            "Second request should produce exactly 1 observation, got {}",
            req2.results().len()
        );

        // Extract embeddings from both observations.
        let emb1 = match &req1.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => embedding.data(),
            other => {
                prop_assert!(
                    false,
                    "Expected FeaturePrint payload from first request, got {:?}",
                    std::mem::discriminant(other)
                );
                unreachable!()
            }
        };

        let emb2 = match &req2.results()[0].payload {
            ObservationPayload::FeaturePrint { embedding } => embedding.data(),
            other => {
                prop_assert!(
                    false,
                    "Expected FeaturePrint payload from second request, got {:?}",
                    std::mem::discriminant(other)
                );
                unreachable!()
            }
        };

        // Property: cosine similarity between identical image embeddings is 1.0
        // (within floating-point tolerance of 1e-5).
        let similarity = cosine_similarity(emb1, emb2);
        prop_assert!(
            (similarity - 1.0).abs() < 1e-5,
            "Identical images should produce cosine similarity of 1.0, got {}. \
             Image dimensions: [3, {}, {}], embedding lengths: ({}, {})",
            similarity,
            height,
            width,
            emb1.len(),
            emb2.len(),
        );
    }
}
