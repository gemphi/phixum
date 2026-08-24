//! Property-based tests for segmentation and optical flow Vision requests.
//!
//! Feature: phi-ml-apple-task-apis, Task 13.3: Write property tests for segmentation and optical flow
//!
//! **Validates: Requirements 14.1, 14.4**

#![cfg(feature = "vision")]

use phi_oml::vision::pipeline::{
    ImageTensor, ObservationPayload, QualityLevel, VNRequest, VNRequestHandler,
};
use phi_oml::vision::pipeline::requests::{
    VNGenerateOpticalFlowRequest, VNGeneratePersonSegmentationRequest,
};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate valid spatial dimensions for images (height, width).
/// Constrained to reasonable sizes for test performance.
fn arb_spatial_dims() -> impl Strategy<Value = (usize, usize)> {
    (4usize..=64, 4usize..=64)
}

/// Generate a quality level for segmentation requests.
fn arb_quality_level() -> impl Strategy<Value = QualityLevel> {
    prop_oneof![
        Just(QualityLevel::Fast),
        Just(QualityLevel::Balanced),
        Just(QualityLevel::Accurate),
    ]
}

/// Generate pixel values in [0.0, 1.0] for image data.
fn arb_pixel_value() -> impl Strategy<Value = f32> {
    0.0f32..=1.0f32
}

/// Generate a pair of RGB image tensors with the same spatial dimensions
/// (for optical flow computation between consecutive frames).
fn arb_image_pair() -> impl Strategy<Value = (ImageTensor, ImageTensor, usize, usize)> {
    arb_spatial_dims().prop_flat_map(|(height, width)| {
        let len = 3 * height * width;
        (
            proptest::collection::vec(arb_pixel_value(), len),
            proptest::collection::vec(arb_pixel_value(), len),
            Just(height),
            Just(width),
        )
            .prop_map(move |(data1, data2, h, w)| {
                let img1 = ImageTensor::new(data1, vec![3, h, w]).unwrap();
                let img2 = ImageTensor::new(data2, vec![3, h, w]).unwrap();
                (img1, img2, h, w)
            })
    })
}

// ─── Property 21: Segmentation Mask Dimensions and Values ───────────────────
// **Validates: Requirements 14.1**
//
// For all valid input images and quality levels, the person segmentation mask
// produced by VNGeneratePersonSegmentationRequest has shape [H, W] (2D) and
// all pixel values are in the range [0.0, 1.0].

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_segmentation_mask_dimensions_and_values(
        (height, width) in arb_spatial_dims(),
        quality in arb_quality_level(),
        pixel_val in arb_pixel_value(),
    ) {
        // Create an RGB image [3, H, W] with uniform pixel value
        let image_data = vec![pixel_val; 3 * height * width];
        let image = ImageTensor::new(image_data, vec![3, height, width]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNGeneratePersonSegmentationRequest::new(quality);
        request.execute(&handler).unwrap();

        // Should produce exactly one observation
        let results = request.results();
        prop_assert_eq!(
            results.len(),
            1,
            "Expected exactly 1 observation, got {}",
            results.len()
        );

        match &results[0].payload {
            ObservationPayload::PersonSegmentation { mask } => {
                let mask_shape = mask.shape();

                // Property: mask is 2D [H, W]
                prop_assert_eq!(
                    mask_shape.len(),
                    2,
                    "Segmentation mask should be 2D [H, W], got shape {:?}",
                    mask_shape
                );

                // Property: mask spatial dimensions are positive
                prop_assert!(
                    mask_shape[0] > 0 && mask_shape[1] > 0,
                    "Mask dimensions must be positive, got {:?}",
                    mask_shape
                );

                // Property: all mask values are in [0.0, 1.0]
                for (i, &val) in mask.data().iter().enumerate() {
                    prop_assert!(
                        val >= 0.0 && val <= 1.0,
                        "Mask pixel at index {} has value {} which is outside [0.0, 1.0]. \
                         Image shape: [3, {}, {}], quality: {:?}",
                        i,
                        val,
                        height,
                        width,
                        quality,
                    );
                }

                // Property: mask data length matches shape product
                let expected_len = mask_shape[0] * mask_shape[1];
                prop_assert_eq!(
                    mask.data().len(),
                    expected_len,
                    "Mask data length {} doesn't match shape {:?} (expected {})",
                    mask.data().len(),
                    mask_shape,
                    expected_len,
                );
            }
            other => {
                prop_assert!(
                    false,
                    "Expected PersonSegmentation payload, got {:?}",
                    std::mem::discriminant(other)
                );
            }
        }
    }
}

// ─── Property 22: Optical Flow Output Shape ─────────────────────────────────
// **Validates: Requirements 14.4**
//
// For all pairs of consecutive image frames with the same spatial dimensions,
// VNGenerateOpticalFlowRequest produces a flow field tensor of shape [H, W, 2]
// containing per-pixel (dx, dy) motion vectors.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_optical_flow_output_shape(
        (frame1, frame2, height, width) in arb_image_pair(),
    ) {
        let handler1 = VNRequestHandler::new(frame1).unwrap();
        let handler2 = VNRequestHandler::new(frame2).unwrap();

        let mut request = VNGenerateOpticalFlowRequest::new();

        // First frame: should produce no observations (stores frame internally)
        request.execute(&handler1).unwrap();
        prop_assert!(
            request.results().is_empty(),
            "First frame should produce no observations, got {}",
            request.results().len()
        );

        // Second frame: should produce a flow field observation
        request.execute(&handler2).unwrap();
        let results = request.results();
        prop_assert_eq!(
            results.len(),
            1,
            "Second frame should produce exactly 1 observation, got {}",
            results.len()
        );

        match &results[0].payload {
            ObservationPayload::OpticalFlow { flow_field } => {
                let flow_shape = flow_field.shape();

                // Property: flow field is 3D [H, W, 2]
                prop_assert_eq!(
                    flow_shape.len(),
                    3,
                    "Optical flow field should be 3D [H, W, 2], got shape {:?}",
                    flow_shape
                );

                // Property: spatial dimensions match input image
                prop_assert_eq!(
                    flow_shape[0],
                    height,
                    "Flow field height {} doesn't match input height {}. Shape: {:?}",
                    flow_shape[0],
                    height,
                    flow_shape,
                );
                prop_assert_eq!(
                    flow_shape[1],
                    width,
                    "Flow field width {} doesn't match input width {}. Shape: {:?}",
                    flow_shape[1],
                    width,
                    flow_shape,
                );

                // Property: last dimension is 2 (dx, dy)
                prop_assert_eq!(
                    flow_shape[2],
                    2,
                    "Flow field last dimension should be 2 (dx, dy), got {}. Shape: {:?}",
                    flow_shape[2],
                    flow_shape,
                );

                // Property: flow data length matches shape product
                let expected_len = height * width * 2;
                prop_assert_eq!(
                    flow_field.data().len(),
                    expected_len,
                    "Flow field data length {} doesn't match expected {} for shape {:?}",
                    flow_field.data().len(),
                    expected_len,
                    flow_shape,
                );

                // Property: all flow values are finite (no NaN or Inf)
                for (i, &val) in flow_field.data().iter().enumerate() {
                    prop_assert!(
                        val.is_finite(),
                        "Flow field value at index {} is not finite: {}. \
                         Image dimensions: {}x{}",
                        i,
                        val,
                        height,
                        width,
                    );
                }
            }
            other => {
                prop_assert!(
                    false,
                    "Expected OpticalFlow payload, got {:?}",
                    std::mem::discriminant(other)
                );
            }
        }
    }
}
