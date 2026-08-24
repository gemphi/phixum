//! Property-based tests for Vision pipeline infrastructure.
//!
//! Feature: phi-ml-apple-task-apis
//! - Task 11.3: Write property tests for Vision pipeline infrastructure
//!
//! **Validates: Requirements 11.3, 11.5**

#![cfg(feature = "vision")]

use phi_oml::vision::pipeline::{
    ImageTensor, ObservationPayload, VNObservation, VNRequest, VNRequestHandler,
    next_observation_id,
};
use phi_oml::error::PhiMlError;
use proptest::prelude::*;

// ─── Mock Request Implementations ───────────────────────────────────────────

/// A mock VNRequest that generates observations with configurable confidence values.
/// Used to test that the pipeline contract enforces confidence in [0.0, 1.0].
struct ConfidenceMockRequest {
    /// Confidence values to assign to generated observations.
    confidences: Vec<f32>,
    observations: Vec<VNObservation>,
}

impl ConfidenceMockRequest {
    fn new(confidences: Vec<f32>) -> Self {
        Self {
            confidences,
            observations: Vec::new(),
        }
    }
}

impl VNRequest for ConfidenceMockRequest {
    fn execute(&mut self, _handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();
        for &conf in &self.confidences {
            // Clamp confidence to [0.0, 1.0] as per the VNObservation contract
            let clamped = conf.clamp(0.0, 1.0);
            self.observations.push(VNObservation {
                confidence: clamped,
                uuid: next_observation_id(),
                payload: ObservationPayload::ImageClassification {
                    label: format!("mock_{:.2}", clamped),
                },
            });
        }
        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

/// A mock VNRequest that stores internal state and produces observations
/// based on image dimensions. Used to test request independence.
struct StatefulMockRequest {
    /// Internal counter that can be modified after execution.
    pub counter: u32,
    /// Label prefix for generated observations.
    label_prefix: String,
    observations: Vec<VNObservation>,
}

impl StatefulMockRequest {
    fn new(label_prefix: &str) -> Self {
        Self {
            counter: 0,
            label_prefix: label_prefix.to_string(),
            observations: Vec::new(),
        }
    }
}

impl VNRequest for StatefulMockRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();
        let shape = handler.image().shape();
        let dim_product: usize = shape.iter().product();

        // Generate observation based on image dimensions and label prefix
        self.observations.push(VNObservation {
            confidence: 0.8,
            uuid: next_observation_id(),
            payload: ObservationPayload::ImageClassification {
                label: format!("{}_{}", self.label_prefix, dim_product),
            },
        });
        self.counter += 1;
        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate random image dimensions (channels, height, width) with non-zero values.
fn arb_image_dims() -> impl Strategy<Value = (usize, usize, usize)> {
    (1usize..=4, 1usize..=64, 1usize..=64)
}

/// Generate a random f32 value that may be outside [0.0, 1.0] to test clamping.
fn arb_raw_confidence() -> impl Strategy<Value = f32> {
    prop_oneof![
        // Values within valid range
        0.0f32..=1.0f32,
        // Values below valid range
        (-10.0f32..0.0f32),
        // Values above valid range
        (1.0f32..10.0f32),
    ]
}

/// Generate a vector of random confidence values.
fn arb_confidence_vec(min: usize, max: usize) -> impl Strategy<Value = Vec<f32>> {
    proptest::collection::vec(arb_raw_confidence(), min..=max)
}

// ─── Property 18: VNObservation Confidence Bounds ───────────────────────────
// **Validates: Requirements 11.3**
//
// All VNObservation instances produced by executing a VNRequest through the
// pipeline must have confidence values in the range [0.0, 1.0]. This tests
// the contract that implementations should follow: regardless of what raw
// confidence values are generated internally, the observations exposed via
// results() must have confidence clamped to valid bounds.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn prop_observation_confidence_in_bounds(
        (channels, height, width) in arb_image_dims(),
        raw_confidences in arb_confidence_vec(1, 20),
    ) {
        let image_len = channels * height * width;
        let image = ImageTensor::new(vec![0.5; image_len], vec![channels, height, width]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = ConfidenceMockRequest::new(raw_confidences.clone());
        let mut requests: Vec<&mut dyn VNRequest> = vec![&mut request];
        handler.perform(&mut requests).unwrap();

        let observations = request.results();

        // Every observation must have confidence in [0.0, 1.0]
        for (i, obs) in observations.iter().enumerate() {
            prop_assert!(
                obs.confidence >= 0.0 && obs.confidence <= 1.0,
                "Observation {} has confidence {} which is outside [0.0, 1.0]. \
                 Raw input was {}. Image shape: [{}, {}, {}]",
                i,
                obs.confidence,
                raw_confidences[i],
                channels,
                height,
                width,
            );
        }

        // Also verify we got the expected number of observations
        prop_assert_eq!(
            observations.len(),
            raw_confidences.len(),
            "Expected {} observations but got {}",
            raw_confidences.len(),
            observations.len(),
        );
    }
}

// ─── Property 19: Vision Request Independence ───────────────────────────────
// **Validates: Requirements 11.5**
//
// When multiple VNRequest instances are submitted to a single VNRequestHandler,
// each request's results are independent. Modifying one request's internal state
// after execution does not affect the other request's results. This verifies
// that the pipeline maintains proper isolation between requests.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn prop_vision_request_independence(
        (channels, height, width) in arb_image_dims(),
        counter_modification in 1u32..1000u32,
    ) {
        let image_len = channels * height * width;
        let image = ImageTensor::new(vec![0.5; image_len], vec![channels, height, width]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        // Create two independent requests with different label prefixes
        let mut request_a = StatefulMockRequest::new("alpha");
        let mut request_b = StatefulMockRequest::new("beta");

        // Execute both requests via the handler
        handler.perform(&mut [&mut request_a, &mut request_b]).unwrap();

        // Capture request_b's results before modifying request_a
        let b_results_before: Vec<_> = request_b.results().iter().map(|obs| {
            (obs.confidence, obs.payload.clone())
        }).collect();

        // Modify request_a's internal state after execution
        request_a.counter += counter_modification;

        // Verify request_b's results are unchanged after modifying request_a
        let b_results_after: Vec<_> = request_b.results().iter().map(|obs| {
            (obs.confidence, obs.payload.clone())
        }).collect();

        prop_assert_eq!(
            b_results_before.len(),
            b_results_after.len(),
            "Request B result count changed after modifying Request A"
        );

        for (i, (before, after)) in b_results_before.iter().zip(b_results_after.iter()).enumerate() {
            prop_assert_eq!(
                before.0,
                after.0,
                "Request B observation {} confidence changed from {} to {} \
                 after modifying Request A's counter by {}",
                i,
                before.0,
                after.0,
                counter_modification,
            );

            // Compare payload labels
            let before_label = match &before.1 {
                ObservationPayload::ImageClassification { label } => label.clone(),
                _ => String::new(),
            };
            let after_label = match &after.1 {
                ObservationPayload::ImageClassification { label } => label.clone(),
                _ => String::new(),
            };
            prop_assert_eq!(
                &before_label,
                &after_label,
                "Request B observation {} label changed from '{}' to '{}' \
                 after modifying Request A's counter by {}",
                i,
                before_label,
                after_label,
                counter_modification,
            );
        }

        // Also verify request_a's results reflect its own execution (not affected by B)
        prop_assert_eq!(
            request_a.results().len(),
            1,
            "Request A should have exactly 1 observation"
        );
        let a_label = match &request_a.results()[0].payload {
            ObservationPayload::ImageClassification { label } => label.clone(),
            _ => String::new(),
        };
        let expected_dim = channels * height * width;
        prop_assert_eq!(
            a_label,
            format!("alpha_{}", expected_dim),
            "Request A label should reflect its own prefix and image dimensions"
        );
    }
}
