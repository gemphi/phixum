//! Video frame processor with temporal state tracking.
//!
//! Provides [`VNVideoProcessor`] which processes video frame sequences by
//! dispatching a set of [`VNRequest`] instances per-frame and maintaining
//! temporal state (frame index counter) for tracking requests.
//!
//! # Example
//!
//! ```ignore
//! use phi_oml::vision::pipeline::{VNVideoProcessor, ImageTensor};
//!
//! let requests: Vec<Box<dyn VNRequest>> = vec![/* ... */];
//! let mut processor = VNVideoProcessor::new(requests);
//!
//! let frame = ImageTensor::zeros(vec![3, 224, 224]);
//! let results = processor.process_frame(frame).unwrap();
//! assert_eq!(processor.frame_index(), 1);
//! ```

use crate::error::PhiMlError;
use super::{ImageTensor, VNObservation, VNRequest, VNRequestHandler};

/// Video frame processor that dispatches Vision requests per-frame.
///
/// Accepts a set of [`VNRequest`] instances and processes video frame sequences
/// by executing all requests against each frame. Maintains a frame index counter
/// for temporal state tracking.
pub struct VNVideoProcessor {
    /// The set of requests to execute on each frame.
    requests: Vec<Box<dyn VNRequest>>,
    /// The current frame index (incremented after each `process_frame` call).
    frame_index: usize,
}

impl VNVideoProcessor {
    /// Create a new video processor with the given set of requests.
    ///
    /// The requests will be executed in order against each frame submitted
    /// via [`process_frame`](Self::process_frame).
    pub fn new(requests: Vec<Box<dyn VNRequest>>) -> Self {
        Self {
            requests,
            frame_index: 0,
        }
    }

    /// Process a single video frame by executing all requests against it.
    ///
    /// Creates a [`VNRequestHandler`] for the frame, executes each request,
    /// collects the observation results per request, and increments the
    /// frame counter.
    ///
    /// # Returns
    ///
    /// A `Vec<Vec<VNObservation>>` where the outer vector has one entry per
    /// request (in the same order as the requests were provided), and each
    /// inner vector contains the observations produced by that request.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InvalidDimensions` if the frame has zero dimensions.
    /// Returns any error produced by a request's `execute` method.
    pub fn process_frame(
        &mut self,
        frame: ImageTensor,
    ) -> Result<Vec<Vec<VNObservation>>, PhiMlError> {
        let handler = VNRequestHandler::new(frame)?;

        let mut all_results = Vec::with_capacity(self.requests.len());

        for request in self.requests.iter_mut() {
            request.execute(&handler)?;
            all_results.push(request.results().to_vec());
        }

        self.frame_index += 1;

        Ok(all_results)
    }

    /// Returns the current frame index.
    ///
    /// This is the number of frames that have been successfully processed
    /// so far. Starts at 0 and increments by 1 after each successful
    /// [`process_frame`](Self::process_frame) call.
    pub fn frame_index(&self) -> usize {
        self.frame_index
    }

    /// Returns a reference to the requests held by this processor.
    pub fn requests(&self) -> &[Box<dyn VNRequest>] {
        &self.requests
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vision::pipeline::next_observation_id;
    use crate::vision::pipeline::ObservationPayload;

    /// A mock request that produces one observation per execution with a
    /// label containing the frame shape info.
    struct MockVideoRequest {
        observations: Vec<VNObservation>,
    }

    impl MockVideoRequest {
        fn new() -> Self {
            Self {
                observations: Vec::new(),
            }
        }
    }

    impl VNRequest for MockVideoRequest {
        fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
            let shape = handler.image().shape();
            self.observations.push(VNObservation {
                confidence: 0.9,
                uuid: next_observation_id(),
                payload: ObservationPayload::ImageClassification {
                    label: format!("frame_{}x{}", shape[0], shape.get(1).unwrap_or(&0)),
                },
            });
            Ok(())
        }

        fn results(&self) -> &[VNObservation] {
            &self.observations
        }
    }

    /// A mock request that accumulates observations across frames (simulating
    /// temporal tracking behavior).
    struct AccumulatingRequest {
        observations: Vec<VNObservation>,
        call_count: usize,
    }

    impl AccumulatingRequest {
        fn new() -> Self {
            Self {
                observations: Vec::new(),
                call_count: 0,
            }
        }
    }

    impl VNRequest for AccumulatingRequest {
        fn execute(&mut self, _handler: &VNRequestHandler) -> Result<(), PhiMlError> {
            self.call_count += 1;
            self.observations.push(VNObservation {
                confidence: 0.8,
                uuid: next_observation_id(),
                payload: ObservationPayload::ImageClassification {
                    label: format!("call_{}", self.call_count),
                },
            });
            Ok(())
        }

        fn results(&self) -> &[VNObservation] {
            &self.observations
        }
    }

    /// A mock request that fails on execution.
    struct FailingVideoRequest;

    impl VNRequest for FailingVideoRequest {
        fn execute(&mut self, _handler: &VNRequestHandler) -> Result<(), PhiMlError> {
            Err(PhiMlError::Runtime {
                operation: "FailingVideoRequest::execute".to_string(),
                cause: "intentional test failure".to_string(),
            })
        }

        fn results(&self) -> &[VNObservation] {
            &[]
        }
    }

    #[test]
    fn test_new_processor_starts_at_frame_zero() {
        let processor = VNVideoProcessor::new(Vec::new());
        assert_eq!(processor.frame_index(), 0);
    }

    #[test]
    fn test_process_frame_increments_counter() {
        let requests: Vec<Box<dyn VNRequest>> = vec![Box::new(MockVideoRequest::new())];
        let mut processor = VNVideoProcessor::new(requests);

        let frame = ImageTensor::zeros(vec![3, 64, 64]);
        let result = processor.process_frame(frame);
        assert!(result.is_ok());
        assert_eq!(processor.frame_index(), 1);

        let frame2 = ImageTensor::zeros(vec![3, 64, 64]);
        let result2 = processor.process_frame(frame2);
        assert!(result2.is_ok());
        assert_eq!(processor.frame_index(), 2);
    }

    #[test]
    fn test_process_frame_returns_results_per_request() {
        let requests: Vec<Box<dyn VNRequest>> = vec![
            Box::new(MockVideoRequest::new()),
            Box::new(MockVideoRequest::new()),
        ];
        let mut processor = VNVideoProcessor::new(requests);

        let frame = ImageTensor::zeros(vec![3, 32, 32]);
        let results = processor.process_frame(frame).unwrap();

        // One result vector per request
        assert_eq!(results.len(), 2);
        // Each request produced one observation
        assert_eq!(results[0].len(), 1);
        assert_eq!(results[1].len(), 1);
    }

    #[test]
    fn test_process_frame_with_no_requests() {
        let mut processor = VNVideoProcessor::new(Vec::new());

        let frame = ImageTensor::zeros(vec![3, 16, 16]);
        let results = processor.process_frame(frame).unwrap();

        assert!(results.is_empty());
        assert_eq!(processor.frame_index(), 1);
    }

    #[test]
    fn test_process_frame_zero_dimension_error() {
        let requests: Vec<Box<dyn VNRequest>> = vec![Box::new(MockVideoRequest::new())];
        let mut processor = VNVideoProcessor::new(requests);

        let frame = ImageTensor::zeros(vec![3, 0, 64]);
        let result = processor.process_frame(frame);

        assert!(result.is_err());
        // Frame counter should NOT increment on error
        assert_eq!(processor.frame_index(), 0);
    }

    #[test]
    fn test_process_frame_request_failure_does_not_increment() {
        let requests: Vec<Box<dyn VNRequest>> = vec![Box::new(FailingVideoRequest)];
        let mut processor = VNVideoProcessor::new(requests);

        let frame = ImageTensor::zeros(vec![3, 64, 64]);
        let result = processor.process_frame(frame);

        assert!(result.is_err());
        // Frame counter should NOT increment on request failure
        assert_eq!(processor.frame_index(), 0);
    }

    #[test]
    fn test_temporal_state_accumulates_across_frames() {
        let requests: Vec<Box<dyn VNRequest>> = vec![Box::new(AccumulatingRequest::new())];
        let mut processor = VNVideoProcessor::new(requests);

        // Process 3 frames
        for i in 0..3 {
            let frame = ImageTensor::zeros(vec![3, 32, 32]);
            let results = processor.process_frame(frame).unwrap();
            // The accumulating request keeps all observations, so after frame i+1
            // it has i+1 observations total
            assert_eq!(results[0].len(), i + 1);
        }

        assert_eq!(processor.frame_index(), 3);
    }

    #[test]
    fn test_process_multiple_frames_sequentially() {
        let requests: Vec<Box<dyn VNRequest>> = vec![Box::new(MockVideoRequest::new())];
        let mut processor = VNVideoProcessor::new(requests);

        for expected_idx in 0..5 {
            let frame = ImageTensor::zeros(vec![3, 64, 64]);
            let results = processor.process_frame(frame).unwrap();
            assert!(!results.is_empty());
            assert_eq!(processor.frame_index(), expected_idx + 1);
        }
    }

    #[test]
    fn test_requests_accessor() {
        let requests: Vec<Box<dyn VNRequest>> = vec![
            Box::new(MockVideoRequest::new()),
            Box::new(MockVideoRequest::new()),
            Box::new(MockVideoRequest::new()),
        ];
        let processor = VNVideoProcessor::new(requests);
        assert_eq!(processor.requests().len(), 3);
    }
}
