//! Object and rectangle tracking requests.
//!
//! Provides Vision requests for tracking objects and rectangles across
//! consecutive video frames, matching Apple's VNTrackObjectRequest and
//! VNTrackRectangleRequest patterns.
//!
//! Tracking requests maintain temporal state across frames. When tracking
//! confidence drops below a configurable threshold (default 0.3), the
//! observation is marked as lost and the tracked position ceases updating.

use crate::error::PhiMlError;
use crate::vision::types::{BoundingBox, LandmarkPoint};
use crate::vision::pipeline::{
    next_observation_id, ObservationPayload, VNObservation, VNRequest, VNRequestHandler,
};

// ─── Constants ──────────────────────────────────────────────────────────────

/// Default confidence threshold below which tracking is considered lost.
const DEFAULT_CONFIDENCE_THRESHOLD: f32 = 0.3;

// ─── VNTrackObjectRequest ───────────────────────────────────────────────────

/// Tracks an object across consecutive frames using a bounding box.
///
/// Accepts an initial `BoundingBox` observation and tracks the object across
/// subsequent frames, returning updated `BoundingBox` observations with
/// tracking confidence. When confidence drops below the configured threshold
/// (default 0.3), the observation is marked as lost.
///
/// # Lifecycle
///
/// 1. Create with an initial bounding box via [`VNTrackObjectRequest::new`]
/// 2. Execute against consecutive frames via [`VNRequest::execute`]
/// 3. Each execution produces a `TrackedObject` observation with updated position
/// 4. When confidence drops below threshold, `is_lost` becomes `true`
/// 5. Once lost, the tracked position ceases updating
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNTrackObjectRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
/// use phi_oml::vision::types::BoundingBox;
///
/// let initial_bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
/// let mut request = VNTrackObjectRequest::new(initial_bbox);
///
/// let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// request.execute(&handler).unwrap();
/// // Check tracking result
/// let obs = &request.results()[0];
/// ```
#[derive(Debug, Clone)]
pub struct VNTrackObjectRequest {
    /// Current tracked bounding box.
    current_bbox: BoundingBox,
    /// Whether tracking has been lost.
    is_lost: bool,
    /// Confidence threshold below which tracking is marked as lost.
    confidence_threshold: f32,
    /// Number of frames processed.
    frame_count: usize,
    /// Previous frame data hash for motion estimation.
    previous_data_hash: Option<f32>,
    observations: Vec<VNObservation>,
}

impl VNTrackObjectRequest {
    /// Creates a new object tracking request with the given initial bounding box.
    pub fn new(initial_bbox: BoundingBox) -> Self {
        Self {
            current_bbox: initial_bbox,
            is_lost: false,
            confidence_threshold: DEFAULT_CONFIDENCE_THRESHOLD,
            frame_count: 0,
            previous_data_hash: None,
            observations: Vec::new(),
        }
    }

    /// Creates a new object tracking request with a custom confidence threshold.
    pub fn with_threshold(initial_bbox: BoundingBox, confidence_threshold: f32) -> Self {
        Self {
            current_bbox: initial_bbox,
            is_lost: false,
            confidence_threshold: confidence_threshold.clamp(0.0, 1.0),
            frame_count: 0,
            previous_data_hash: None,
            observations: Vec::new(),
        }
    }

    /// Returns the current confidence threshold.
    pub fn confidence_threshold(&self) -> f32 {
        self.confidence_threshold
    }

    /// Returns whether tracking has been lost.
    pub fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// Resets the tracking state with a new initial bounding box.
    pub fn reset(&mut self, initial_bbox: BoundingBox) {
        self.current_bbox = initial_bbox;
        self.is_lost = false;
        self.frame_count = 0;
        self.previous_data_hash = None;
        self.observations.clear();
    }
}

impl VNRequest for VNTrackObjectRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();
        self.frame_count += 1;

        let data = handler.image().data();
        let current_hash = compute_data_hash(data);

        // If already lost, continue reporting lost state without updating position.
        if self.is_lost {
            self.observations.push(VNObservation {
                confidence: 0.0,
                uuid: next_observation_id(),
                payload: ObservationPayload::TrackedObject {
                    bounding_box: self.current_bbox.clone(),
                    is_lost: true,
                },
            });
            return Ok(());
        }

        // Compute tracking confidence based on frame similarity.
        let confidence = compute_tracking_confidence(
            self.previous_data_hash,
            current_hash,
            self.frame_count,
        );

        // Check if confidence dropped below threshold.
        if confidence < self.confidence_threshold {
            self.is_lost = true;
            self.observations.push(VNObservation {
                confidence,
                uuid: next_observation_id(),
                payload: ObservationPayload::TrackedObject {
                    bounding_box: self.current_bbox.clone(),
                    is_lost: true,
                },
            });
        } else {
            // Update tracked position with simulated motion.
            let updated_bbox = update_bounding_box(
                &self.current_bbox,
                data,
                self.frame_count,
            );
            self.current_bbox = updated_bbox.clone();

            self.observations.push(VNObservation {
                confidence,
                uuid: next_observation_id(),
                payload: ObservationPayload::TrackedObject {
                    bounding_box: updated_bbox,
                    is_lost: false,
                },
            });
        }

        self.previous_data_hash = Some(current_hash);
        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNTrackRectangleRequest ────────────────────────────────────────────────

/// Tracks a rectangle (defined by four corner points) across consecutive frames.
///
/// Accepts an initial rectangle observation (four corner points) and tracks
/// the rectangle across subsequent frames, returning updated corner positions.
/// When confidence drops below the configured threshold (default 0.3), the
/// observation is marked as lost.
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::requests::VNTrackRectangleRequest;
/// use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest, ImageTensor};
/// use phi_oml::vision::types::LandmarkPoint;
///
/// let corners = [
///     LandmarkPoint::new_2d(0.2, 0.2),
///     LandmarkPoint::new_2d(0.8, 0.2),
///     LandmarkPoint::new_2d(0.8, 0.8),
///     LandmarkPoint::new_2d(0.2, 0.8),
/// ];
/// let mut request = VNTrackRectangleRequest::new(corners);
///
/// let image = ImageTensor::new(vec![0.5; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// request.execute(&handler).unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct VNTrackRectangleRequest {
    /// Current tracked rectangle corners.
    current_corners: [LandmarkPoint; 4],
    /// Whether tracking has been lost.
    is_lost: bool,
    /// Confidence threshold below which tracking is marked as lost.
    confidence_threshold: f32,
    /// Number of frames processed.
    frame_count: usize,
    /// Previous frame data hash for motion estimation.
    previous_data_hash: Option<f32>,
    observations: Vec<VNObservation>,
}

impl VNTrackRectangleRequest {
    /// Creates a new rectangle tracking request with the given initial corners.
    pub fn new(initial_corners: [LandmarkPoint; 4]) -> Self {
        Self {
            current_corners: initial_corners,
            is_lost: false,
            confidence_threshold: DEFAULT_CONFIDENCE_THRESHOLD,
            frame_count: 0,
            previous_data_hash: None,
            observations: Vec::new(),
        }
    }

    /// Creates a new rectangle tracking request with a custom confidence threshold.
    pub fn with_threshold(
        initial_corners: [LandmarkPoint; 4],
        confidence_threshold: f32,
    ) -> Self {
        Self {
            current_corners: initial_corners,
            is_lost: false,
            confidence_threshold: confidence_threshold.clamp(0.0, 1.0),
            frame_count: 0,
            previous_data_hash: None,
            observations: Vec::new(),
        }
    }

    /// Returns the current confidence threshold.
    pub fn confidence_threshold(&self) -> f32 {
        self.confidence_threshold
    }

    /// Returns whether tracking has been lost.
    pub fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// Resets the tracking state with new initial corners.
    pub fn reset(&mut self, initial_corners: [LandmarkPoint; 4]) {
        self.current_corners = initial_corners;
        self.is_lost = false;
        self.frame_count = 0;
        self.previous_data_hash = None;
        self.observations.clear();
    }
}

impl VNRequest for VNTrackRectangleRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();
        self.frame_count += 1;

        let data = handler.image().data();
        let current_hash = compute_data_hash(data);

        // If already lost, continue reporting lost state without updating position.
        if self.is_lost {
            self.observations.push(VNObservation {
                confidence: 0.0,
                uuid: next_observation_id(),
                payload: ObservationPayload::TrackedRectangle {
                    corners: self.current_corners.clone(),
                    is_lost: true,
                },
            });
            return Ok(());
        }

        // Compute tracking confidence based on frame similarity.
        let confidence = compute_tracking_confidence(
            self.previous_data_hash,
            current_hash,
            self.frame_count,
        );

        // Check if confidence dropped below threshold.
        if confidence < self.confidence_threshold {
            self.is_lost = true;
            self.observations.push(VNObservation {
                confidence,
                uuid: next_observation_id(),
                payload: ObservationPayload::TrackedRectangle {
                    corners: self.current_corners.clone(),
                    is_lost: true,
                },
            });
        } else {
            // Update tracked corners with simulated motion.
            let updated_corners = update_corners(
                &self.current_corners,
                data,
                self.frame_count,
            );
            self.current_corners = updated_corners.clone();

            self.observations.push(VNObservation {
                confidence,
                uuid: next_observation_id(),
                payload: ObservationPayload::TrackedRectangle {
                    corners: updated_corners,
                    is_lost: false,
                },
            });
        }

        self.previous_data_hash = Some(current_hash);
        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Compute a simple hash of image data for frame comparison.
fn compute_data_hash(data: &[f32]) -> f32 {
    if data.is_empty() {
        return 0.0;
    }
    let sample_step = (data.len() / 64).max(1);
    data.iter().step_by(sample_step).sum::<f32>()
}

/// Compute tracking confidence based on frame-to-frame similarity.
///
/// Confidence starts at 1.0 for the first frame (no previous data) and
/// decreases as frames become more dissimilar from the previous frame.
fn compute_tracking_confidence(
    previous_hash: Option<f32>,
    current_hash: f32,
    frame_count: usize,
) -> f32 {
    match previous_hash {
        None => {
            // First frame: maximum confidence (tracking just initialized).
            1.0
        }
        Some(prev) => {
            // Compute similarity between frames.
            let diff = (current_hash - prev).abs();
            let max_val = prev.abs().max(current_hash.abs()).max(1.0);
            let normalized_diff = diff / max_val;

            // Confidence decreases with frame dissimilarity and frame count.
            let base_confidence = (1.0 - normalized_diff).max(0.0);
            let decay = 1.0 / (1.0 + frame_count as f32 * 0.01);

            (base_confidence * decay).clamp(0.0, 1.0)
        }
    }
}

/// Update a bounding box with simulated motion based on frame data.
fn update_bounding_box(
    bbox: &BoundingBox,
    data: &[f32],
    frame_count: usize,
) -> BoundingBox {
    // Simulate small motion based on image content.
    let motion_scale = 0.005;
    let dx = if data.len() > 10 {
        (data[frame_count % data.len()] - 0.5) * motion_scale
    } else {
        0.0
    };
    let dy = if data.len() > 20 {
        (data[(frame_count * 3) % data.len()] - 0.5) * motion_scale
    } else {
        0.0
    };

    BoundingBox::new(
        (bbox.x + dx).clamp(0.0, 1.0),
        (bbox.y + dy).clamp(0.0, 1.0),
        bbox.width,
        bbox.height,
    )
}

/// Update rectangle corners with simulated motion based on frame data.
fn update_corners(
    corners: &[LandmarkPoint; 4],
    data: &[f32],
    frame_count: usize,
) -> [LandmarkPoint; 4] {
    let motion_scale = 0.003;
    let dx = if data.len() > 10 {
        (data[frame_count % data.len()] - 0.5) * motion_scale
    } else {
        0.0
    };
    let dy = if data.len() > 20 {
        (data[(frame_count * 3) % data.len()] - 0.5) * motion_scale
    } else {
        0.0
    };

    [
        LandmarkPoint::new_2d(corners[0].x + dx, corners[0].y + dy),
        LandmarkPoint::new_2d(corners[1].x + dx, corners[1].y + dy),
        LandmarkPoint::new_2d(corners[2].x + dx, corners[2].y + dy),
        LandmarkPoint::new_2d(corners[3].x + dx, corners[3].y + dy),
    ]
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vision::pipeline::ImageTensor;

    fn make_handler(value: f32) -> VNRequestHandler {
        let image = ImageTensor::new(vec![value; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        VNRequestHandler::new(image).unwrap()
    }

    // ─── VNTrackObjectRequest Tests ─────────────────────────────────────────

    #[test]
    fn test_track_object_first_frame() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let mut request = VNTrackObjectRequest::new(bbox);

        let handler = make_handler(0.5);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];
        assert!(obs.confidence > DEFAULT_CONFIDENCE_THRESHOLD);
        match &obs.payload {
            ObservationPayload::TrackedObject { is_lost, .. } => {
                assert!(!is_lost);
            }
            _ => panic!("Expected TrackedObject payload"),
        }
    }

    #[test]
    fn test_track_object_consecutive_frames_similar() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let mut request = VNTrackObjectRequest::new(bbox);

        // Similar frames should maintain tracking.
        let handler1 = make_handler(0.5);
        let handler2 = make_handler(0.51);
        let handler3 = make_handler(0.52);

        request.execute(&handler1).unwrap();
        assert!(!request.is_lost());

        request.execute(&handler2).unwrap();
        assert!(!request.is_lost());

        request.execute(&handler3).unwrap();
        assert!(!request.is_lost());
    }

    #[test]
    fn test_track_object_lost_on_dissimilar_frame() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        // Use a very high threshold so tracking is easily lost.
        let mut request = VNTrackObjectRequest::with_threshold(bbox, 0.99);

        let handler1 = make_handler(0.5);
        request.execute(&handler1).unwrap();

        // Very different frame should cause tracking loss with high threshold.
        let handler2 = make_handler(0.0);
        request.execute(&handler2).unwrap();

        assert!(request.is_lost());
        match &request.results()[0].payload {
            ObservationPayload::TrackedObject { is_lost, .. } => {
                assert!(*is_lost);
            }
            _ => panic!("Expected TrackedObject payload"),
        }
    }

    #[test]
    fn test_track_object_stays_lost() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let mut request = VNTrackObjectRequest::with_threshold(bbox, 0.99);

        let handler1 = make_handler(0.5);
        let handler2 = make_handler(0.0);
        let handler3 = make_handler(0.5);

        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();
        assert!(request.is_lost());

        // Even with a similar frame, tracking stays lost.
        request.execute(&handler3).unwrap();
        assert!(request.is_lost());
        assert_eq!(request.results()[0].confidence, 0.0);
    }

    #[test]
    fn test_track_object_reset() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let mut request = VNTrackObjectRequest::with_threshold(bbox.clone(), 0.99);

        let handler1 = make_handler(0.5);
        let handler2 = make_handler(0.0);

        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();
        assert!(request.is_lost());

        // Reset should restore tracking.
        request.reset(bbox);
        assert!(!request.is_lost());

        request.execute(&handler1).unwrap();
        assert!(!request.is_lost());
    }

    #[test]
    fn test_track_object_confidence_bounds() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let mut request = VNTrackObjectRequest::new(bbox);

        let handler = make_handler(0.5);
        request.execute(&handler).unwrap();

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
        }
    }

    #[test]
    fn test_track_object_default_threshold() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let request = VNTrackObjectRequest::new(bbox);
        assert_eq!(request.confidence_threshold(), DEFAULT_CONFIDENCE_THRESHOLD);
    }

    #[test]
    fn test_track_object_custom_threshold() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let request = VNTrackObjectRequest::with_threshold(bbox, 0.5);
        assert_eq!(request.confidence_threshold(), 0.5);
    }

    #[test]
    fn test_track_object_threshold_clamped() {
        let bbox = BoundingBox::new(0.5, 0.5, 0.2, 0.3);
        let request = VNTrackObjectRequest::with_threshold(bbox, 1.5);
        assert_eq!(request.confidence_threshold(), 1.0);
    }

    // ─── VNTrackRectangleRequest Tests ──────────────────────────────────────

    #[test]
    fn test_track_rectangle_first_frame() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let mut request = VNTrackRectangleRequest::new(corners);

        let handler = make_handler(0.5);
        request.execute(&handler).unwrap();

        assert_eq!(request.results().len(), 1);
        let obs = &request.results()[0];
        assert!(obs.confidence > DEFAULT_CONFIDENCE_THRESHOLD);
        match &obs.payload {
            ObservationPayload::TrackedRectangle { is_lost, corners } => {
                assert!(!is_lost);
                assert_eq!(corners.len(), 4);
            }
            _ => panic!("Expected TrackedRectangle payload"),
        }
    }

    #[test]
    fn test_track_rectangle_consecutive_frames_similar() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let mut request = VNTrackRectangleRequest::new(corners);

        let handler1 = make_handler(0.5);
        let handler2 = make_handler(0.51);

        request.execute(&handler1).unwrap();
        assert!(!request.is_lost());

        request.execute(&handler2).unwrap();
        assert!(!request.is_lost());
    }

    #[test]
    fn test_track_rectangle_lost_on_dissimilar_frame() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let mut request = VNTrackRectangleRequest::with_threshold(corners, 0.99);

        let handler1 = make_handler(0.5);
        request.execute(&handler1).unwrap();

        let handler2 = make_handler(0.0);
        request.execute(&handler2).unwrap();

        assert!(request.is_lost());
        match &request.results()[0].payload {
            ObservationPayload::TrackedRectangle { is_lost, .. } => {
                assert!(*is_lost);
            }
            _ => panic!("Expected TrackedRectangle payload"),
        }
    }

    #[test]
    fn test_track_rectangle_stays_lost() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let mut request = VNTrackRectangleRequest::with_threshold(corners, 0.99);

        let handler1 = make_handler(0.5);
        let handler2 = make_handler(0.0);
        let handler3 = make_handler(0.5);

        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();
        assert!(request.is_lost());

        request.execute(&handler3).unwrap();
        assert!(request.is_lost());
        assert_eq!(request.results()[0].confidence, 0.0);
    }

    #[test]
    fn test_track_rectangle_reset() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let mut request = VNTrackRectangleRequest::with_threshold(corners.clone(), 0.99);

        let handler1 = make_handler(0.5);
        let handler2 = make_handler(0.0);

        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();
        assert!(request.is_lost());

        request.reset(corners);
        assert!(!request.is_lost());

        request.execute(&handler1).unwrap();
        assert!(!request.is_lost());
    }

    #[test]
    fn test_track_rectangle_default_threshold() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let request = VNTrackRectangleRequest::new(corners);
        assert_eq!(request.confidence_threshold(), DEFAULT_CONFIDENCE_THRESHOLD);
    }

    #[test]
    fn test_track_rectangle_confidence_bounds() {
        let corners = [
            LandmarkPoint::new_2d(0.2, 0.2),
            LandmarkPoint::new_2d(0.8, 0.2),
            LandmarkPoint::new_2d(0.8, 0.8),
            LandmarkPoint::new_2d(0.2, 0.8),
        ];
        let mut request = VNTrackRectangleRequest::new(corners);

        let handler = make_handler(0.5);
        request.execute(&handler).unwrap();

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
        }
    }

    // ─── Tracking Confidence Threshold Tests ────────────────────────────────

    #[test]
    fn test_tracking_confidence_first_frame_high() {
        let confidence = compute_tracking_confidence(None, 100.0, 1);
        assert_eq!(confidence, 1.0);
    }

    #[test]
    fn test_tracking_confidence_similar_frames() {
        let confidence = compute_tracking_confidence(Some(100.0), 100.5, 2);
        assert!(confidence > DEFAULT_CONFIDENCE_THRESHOLD);
    }

    #[test]
    fn test_tracking_confidence_dissimilar_frames() {
        let confidence = compute_tracking_confidence(Some(100.0), 0.0, 2);
        assert!(confidence < 0.5);
    }

    #[test]
    fn test_tracking_confidence_bounds() {
        // Various scenarios should always produce confidence in [0.0, 1.0].
        let scenarios = vec![
            (None, 0.0, 1),
            (Some(0.0), 0.0, 1),
            (Some(100.0), 100.0, 1),
            (Some(100.0), 0.0, 100),
            (Some(-50.0), 50.0, 10),
        ];

        for (prev, curr, frame) in scenarios {
            let c = compute_tracking_confidence(prev, curr, frame);
            assert!(
                c >= 0.0 && c <= 1.0,
                "Confidence {} out of bounds for prev={:?}, curr={}, frame={}",
                c, prev, curr, frame
            );
        }
    }
}
