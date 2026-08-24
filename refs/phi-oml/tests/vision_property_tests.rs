//! Property-based tests for vision task models.
//!
//! Feature: phi-ml-apple-task-apis
//! - Task 7.3: Write property test for NMS correctness
//! - Task 7.5: Write property test for style transfer output dimensions
//! - Task 12.2: Write property test for hand pose landmark count
//!
//! **Validates: Requirements 6.4, 7.2, 12.4**

#![cfg(feature = "vision")]

use phi_oml::vision::{BoundingBox, Detection, MLStyleTransfer, StyleTransferConfig, iou, non_maximum_suppression};
use phi_oml::vision::pipeline::{
    ImageTensor, ObservationPayload, VNDetectHumanHandPoseRequest, VNRequest, VNRequestHandler,
};
use proptest::prelude::*;

// ─── NMS Generators ─────────────────────────────────────────────────────────

/// Generate a random bounding box with center in [0.05, 0.95] and dimensions in [0.02, 0.5].
/// Constraining center away from edges ensures the box stays mostly within [0, 1].
fn arb_bounding_box() -> impl Strategy<Value = BoundingBox> {
    (
        0.05f32..0.95f32, // x center
        0.05f32..0.95f32, // y center
        0.02f32..0.5f32,  // width
        0.02f32..0.5f32,  // height
    )
        .prop_map(|(x, y, w, h)| BoundingBox::new(x, y, w, h))
}

/// Generate a random class label from a small set to ensure same-class overlaps occur.
fn arb_class_label() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("cat".to_string()),
        Just("dog".to_string()),
        Just("car".to_string()),
    ]
}

/// Generate a random detection with a bounding box, class label, and confidence.
fn arb_detection() -> impl Strategy<Value = Detection> {
    (arb_bounding_box(), arb_class_label(), 0.01f32..1.0f32).prop_map(
        |(bounding_box, class_label, confidence)| Detection {
            bounding_box,
            class_label,
            confidence,
        },
    )
}

/// Generate a list of random detections.
fn arb_detections(min: usize, max: usize) -> impl Strategy<Value = Vec<Detection>> {
    proptest::collection::vec(arb_detection(), min..=max)
}

/// Generate a valid IoU threshold in (0.0, 1.0).
fn arb_iou_threshold() -> impl Strategy<Value = f32> {
    0.1f32..0.9f32
}

// ─── Property 14: Object Detector NMS Correctness ───────────────────────────
// **Validates: Requirements 6.4**
//
// After applying Non-Maximum Suppression with a given IoU threshold, no two
// remaining same-class detections should have IoU > threshold. This is the
// fundamental invariant of NMS: it eliminates redundant overlapping detections
// within the same class.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_nms_no_same_class_pair_exceeds_iou_threshold(
        detections in arb_detections(1, 30),
        threshold in arb_iou_threshold(),
    ) {
        let mut dets = detections.clone();

        non_maximum_suppression(&mut dets, threshold);

        // Check all pairs of remaining detections
        for i in 0..dets.len() {
            for j in (i + 1)..dets.len() {
                // Only check same-class pairs
                if dets[i].class_label == dets[j].class_label {
                    let overlap = iou(&dets[i].bounding_box, &dets[j].bounding_box);
                    prop_assert!(
                        overlap <= threshold,
                        "NMS invariant violated: same-class detections '{}' at indices {} and {} \
                         have IoU {} which exceeds threshold {}.\n\
                         Detection i: bbox=({}, {}, {}, {}), confidence={}\n\
                         Detection j: bbox=({}, {}, {}, {}), confidence={}",
                        dets[i].class_label,
                        i, j,
                        overlap,
                        threshold,
                        dets[i].bounding_box.x, dets[i].bounding_box.y,
                        dets[i].bounding_box.width, dets[i].bounding_box.height,
                        dets[i].confidence,
                        dets[j].bounding_box.x, dets[j].bounding_box.y,
                        dets[j].bounding_box.width, dets[j].bounding_box.height,
                        dets[j].confidence,
                    );
                }
            }
        }
    }
}

// ─── Style Transfer Generators ──────────────────────────────────────────────

/// Generate random image dimensions: height (1-32), width (1-32), channels (3-4).
fn arb_image_dims() -> impl Strategy<Value = (usize, usize, usize)> {
    (1usize..=32, 1usize..=32, 3usize..=4)
}

// ─── Property 15: Style Transfer Output Dimensions ──────────────────────────
// **Validates: Requirements 7.2**
//
// For all valid content image dimensions (height 1-32, width 1-32, channels 3-4)
// and random pixel data, the output of transfer() has the same length as the
// content image (height * width * channels), preserving spatial dimensions.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    #[test]
    fn prop_style_transfer_output_dimensions(
        (height, width, channels) in arb_image_dims(),
        style_height in 1usize..=16,
        style_width in 1usize..=16,
    ) {
        let content_len = height * width * channels;
        let style_len = style_height * style_width * channels;

        // Generate deterministic pseudo-random pixel data based on dimensions
        let content_image: Vec<f64> = (0..content_len)
            .map(|i| ((i * 7 + 13) % 100) as f64 / 100.0)
            .collect();
        let style_image: Vec<f64> = (0..style_len)
            .map(|i| ((i * 11 + 3) % 100) as f64 / 100.0)
            .collect();

        let config = StyleTransferConfig {
            style_weight: 1e6,
            content_weight: 1.0,
            iterations: 1, // minimal iterations for speed
            learning_rate: 0.01,
        };
        let model = MLStyleTransfer::new(config);

        let result = model.transfer(&style_image, &content_image, (height, width, channels));

        // The transfer should succeed for valid inputs
        prop_assert!(
            result.is_ok(),
            "transfer() failed for shape ({}, {}, {}): {:?}",
            height, width, channels, result.err()
        );

        let output = result.unwrap();

        // Property: output length equals height * width * channels
        prop_assert_eq!(
            output.len(),
            content_len,
            "Output length {} does not match expected content dimensions {} ({}x{}x{})",
            output.len(),
            content_len,
            height,
            width,
            channels
        );
    }
}


// ─── Hand Pose Generators ───────────────────────────────────────────────────

/// Generate random image tensor dimensions suitable for hand pose detection.
/// Hand detection requires at least 64x64 pixels, so we generate images
/// with height and width in [64, 256] to ensure detection can trigger.
fn arb_hand_pose_image_dims() -> impl Strategy<Value = (usize, usize)> {
    (64usize..=256, 64usize..=256)
}

/// Generate a random pixel value in [0.0, 1.0] for image data.
fn arb_pixel_value() -> impl Strategy<Value = f32> {
    0.0f32..1.0f32
}

// ─── Property 20: Hand Pose Landmark Count ──────────────────────────────────
// **Validates: Requirements 12.4**
//
// For any image tensor with spatial dimensions >= 64x64, when
// VNDetectHumanHandPoseRequest produces HandPose observations, each
// observation must contain exactly 21 LandmarkPoint values. This matches
// Apple's 21-point hand skeleton (1 wrist + 4 joints × 5 fingers).

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_hand_pose_landmark_count_is_21(
        (height, width) in arb_hand_pose_image_dims(),
        seed_val in arb_pixel_value(),
    ) {
        let channels = 3usize;
        let total_len = channels * height * width;

        // Generate image data using the seed value to create variation
        // that triggers different detection outcomes
        let data: Vec<f32> = (0..total_len)
            .map(|i| {
                let v = (seed_val + (i as f32 * 0.0031)).fract();
                v.clamp(0.0, 1.0)
            })
            .collect();

        let image = ImageTensor::new(data, vec![channels, height, width]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanHandPoseRequest::new();
        request.execute(&handler).unwrap();

        // For every detected hand, verify exactly 21 landmarks
        for (idx, obs) in request.results().iter().enumerate() {
            match &obs.payload {
                ObservationPayload::HandPose { landmarks } => {
                    prop_assert_eq!(
                        landmarks.len(),
                        21,
                        "Hand observation at index {} has {} landmarks, expected exactly 21. \
                         Image dims: {}x{}x{}, confidence: {}",
                        idx,
                        landmarks.len(),
                        channels,
                        height,
                        width,
                        obs.confidence,
                    );
                }
                other => {
                    prop_assert!(
                        false,
                        "Expected HandPose payload at index {}, got {:?}",
                        idx,
                        std::mem::discriminant(other),
                    );
                }
            }
        }
    }
}
