//! Optical flow computation requests.
//!
//! Provides Vision requests for computing optical flow between consecutive
//! image frames, matching Apple's VNGenerateOpticalFlowRequest and
//! VNTrackOpticalFlowRequest patterns.
//!
//! - [`VNGenerateOpticalFlowRequest`] computes per-pixel motion vectors between
//!   consecutive frames using pixel-wise difference as a simplified flow proxy.
//! - [`VNTrackOpticalFlowRequest`] extends this with temporal smoothing by
//!   incorporating previous flow estimates for consistency.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, ImageTensor, ObservationPayload, VNObservation, VNRequest,
    VNRequestHandler,
};

// ─── VNGenerateOpticalFlowRequest ───────────────────────────────────────────

/// Computes optical flow between consecutive image frames.
///
/// Stores the previous frame internally. On each execution:
/// - If no previous frame exists (first call), produces empty observations
///   and stores the current frame for the next call.
/// - If a previous frame exists, computes a flow field of shape `[H, W, 2]`
///   containing per-pixel `(dx, dy)` motion vectors using pixel-wise difference.
///
/// # Errors
///
/// Returns [`PhiMlError::ShapeMismatch`] if the previous frame and current
/// frame have different spatial dimensions.
///
/// # Example
///
/// ```ignore
/// let mut request = VNGenerateOpticalFlowRequest::new();
/// // First frame — no flow produced
/// request.execute(&handler1).unwrap();
/// assert!(request.results().is_empty());
/// // Second frame — flow field produced
/// request.execute(&handler2).unwrap();
/// assert_eq!(request.results().len(), 1);
/// ```
#[derive(Debug, Clone)]
pub struct VNGenerateOpticalFlowRequest {
    previous_frame: Option<ImageTensor>,
    observations: Vec<VNObservation>,
}

impl VNGenerateOpticalFlowRequest {
    /// Creates a new optical flow generation request with no previous frame.
    pub fn new() -> Self {
        Self {
            previous_frame: None,
            observations: Vec::new(),
        }
    }

    /// Resets the request state, clearing the stored previous frame and
    /// any observations.
    pub fn reset(&mut self) {
        self.previous_frame = None;
        self.observations.clear();
    }
}

impl Default for VNGenerateOpticalFlowRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNGenerateOpticalFlowRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let current = handler.image();
        let current_spatial = spatial_dimensions(current.shape());

        match &self.previous_frame {
            None => {
                // First frame: store it and produce no observations.
                self.previous_frame = Some(current.clone());
                Ok(())
            }
            Some(prev) => {
                let prev_spatial = spatial_dimensions(prev.shape());

                // Validate spatial dimensions match.
                if current_spatial != prev_spatial {
                    return Err(PhiMlError::ShapeMismatch {
                        operation: "VNGenerateOpticalFlowRequest::execute".to_string(),
                        message: format!(
                            "Previous frame spatial dimensions {:?} do not match \
                             current frame spatial dimensions {:?}",
                            prev_spatial, current_spatial
                        ),
                    });
                }

                let (height, width) = current_spatial;
                let flow_field = compute_flow_field(prev, current, height, width);

                self.observations.push(VNObservation {
                    confidence: 1.0,
                    uuid: next_observation_id(),
                    payload: ObservationPayload::OpticalFlow { flow_field },
                });

                // Store current frame as previous for next call.
                self.previous_frame = Some(current.clone());
                Ok(())
            }
        }
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNTrackOpticalFlowRequest ──────────────────────────────────────────────

/// Computes temporally consistent optical flow between consecutive frames.
///
/// Similar to [`VNGenerateOpticalFlowRequest`] but maintains a previous flow
/// estimate for temporal smoothing. The output flow is a weighted blend of the
/// newly computed flow and the previous flow estimate, producing more stable
/// motion vectors across frame sequences.
///
/// # Errors
///
/// Returns [`PhiMlError::ShapeMismatch`] if the previous frame and current
/// frame have different spatial dimensions.
///
/// # Example
///
/// ```ignore
/// let mut request = VNTrackOpticalFlowRequest::new();
/// request.execute(&handler1).unwrap(); // first frame, no output
/// request.execute(&handler2).unwrap(); // produces temporally smoothed flow
/// request.execute(&handler3).unwrap(); // incorporates previous flow estimate
/// ```
#[derive(Debug, Clone)]
pub struct VNTrackOpticalFlowRequest {
    previous_frame: Option<ImageTensor>,
    previous_flow: Option<ImageTensor>,
    observations: Vec<VNObservation>,
    /// Temporal smoothing factor in [0.0, 1.0].
    /// Higher values give more weight to the previous flow estimate.
    smoothing_factor: f32,
}

impl VNTrackOpticalFlowRequest {
    /// Creates a new tracked optical flow request with default smoothing (0.5).
    pub fn new() -> Self {
        Self {
            previous_frame: None,
            previous_flow: None,
            observations: Vec::new(),
            smoothing_factor: 0.5,
        }
    }

    /// Creates a new tracked optical flow request with a custom smoothing factor.
    ///
    /// The smoothing factor controls how much weight is given to the previous
    /// flow estimate. A value of 0.0 means no smoothing (equivalent to
    /// `VNGenerateOpticalFlowRequest`), while 1.0 means the output is entirely
    /// the previous flow.
    pub fn with_smoothing(smoothing_factor: f32) -> Self {
        Self {
            previous_frame: None,
            previous_flow: None,
            observations: Vec::new(),
            smoothing_factor: smoothing_factor.clamp(0.0, 1.0),
        }
    }

    /// Resets the request state, clearing stored frames, flow, and observations.
    pub fn reset(&mut self) {
        self.previous_frame = None;
        self.previous_flow = None;
        self.observations.clear();
    }
}

impl Default for VNTrackOpticalFlowRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNTrackOpticalFlowRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let current = handler.image();
        let current_spatial = spatial_dimensions(current.shape());

        match &self.previous_frame {
            None => {
                // First frame: store it and produce no observations.
                self.previous_frame = Some(current.clone());
                Ok(())
            }
            Some(prev) => {
                let prev_spatial = spatial_dimensions(prev.shape());

                // Validate spatial dimensions match.
                if current_spatial != prev_spatial {
                    return Err(PhiMlError::ShapeMismatch {
                        operation: "VNTrackOpticalFlowRequest::execute".to_string(),
                        message: format!(
                            "Previous frame spatial dimensions {:?} do not match \
                             current frame spatial dimensions {:?}",
                            prev_spatial, current_spatial
                        ),
                    });
                }

                let (height, width) = current_spatial;
                let raw_flow = compute_flow_field(prev, current, height, width);

                // Apply temporal smoothing if we have a previous flow estimate.
                let smoothed_flow = match &self.previous_flow {
                    Some(prev_flow) => {
                        blend_flow_fields(&raw_flow, prev_flow, self.smoothing_factor)
                    }
                    None => raw_flow,
                };

                self.observations.push(VNObservation {
                    confidence: 1.0,
                    uuid: next_observation_id(),
                    payload: ObservationPayload::OpticalFlow {
                        flow_field: smoothed_flow.clone(),
                    },
                });

                // Store state for next call.
                self.previous_frame = Some(current.clone());
                self.previous_flow = Some(smoothed_flow);
                Ok(())
            }
        }
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Extract spatial (height, width) dimensions from a tensor shape.
///
/// Supports common layouts:
/// - `[H, W]` → (H, W)
/// - `[C, H, W]` → (H, W)
/// - `[B, C, H, W]` → (H, W)
/// - `[H, W, C]` — detected when last dim is small (≤4) and first two are larger
fn spatial_dimensions(shape: &[usize]) -> (usize, usize) {
    match shape.len() {
        2 => (shape[0], shape[1]),
        3 => {
            // Heuristic: if last dim is small (channels), treat as [H, W, C]
            // Otherwise treat as [C, H, W]
            if shape[2] <= 4 && shape[0] > 4 && shape[1] > 4 {
                (shape[0], shape[1])
            } else {
                (shape[1], shape[2])
            }
        }
        4 => (shape[2], shape[3]),
        _ => {
            // Fallback: use last two dimensions
            let len = shape.len();
            (shape[len - 2], shape[len - 1])
        }
    }
}

/// Compute a simplified optical flow field between two frames.
///
/// Uses pixel-wise difference as a proxy for motion. The output is an
/// `ImageTensor` of shape `[height, width, 2]` where each pixel contains
/// `(dx, dy)` motion vectors computed from channel-averaged differences.
fn compute_flow_field(
    prev: &ImageTensor,
    current: &ImageTensor,
    height: usize,
    width: usize,
) -> ImageTensor {
    let prev_data = prev.data();
    let curr_data = current.data();
    let num_pixels = height * width;

    // Determine number of channels from total element count.
    let prev_channels = if num_pixels > 0 {
        prev_data.len() / num_pixels
    } else {
        1
    };
    let curr_channels = if num_pixels > 0 {
        curr_data.len() / num_pixels
    } else {
        1
    };

    // Flow field: [H, W, 2] — per-pixel (dx, dy)
    let mut flow_data = vec![0.0f32; height * width * 2];

    for y in 0..height {
        for x in 0..width {
            // Compute channel-averaged intensity at this pixel for both frames.
            let prev_intensity = pixel_intensity(prev_data, x, y, width, prev_channels);
            let curr_intensity = pixel_intensity(curr_data, x, y, width, curr_channels);

            let diff = curr_intensity - prev_intensity;

            // Simplified flow: use horizontal gradient for dx, vertical for dy.
            let dx = if x + 1 < width {
                let curr_right = pixel_intensity(curr_data, x + 1, y, width, curr_channels);
                let prev_right = pixel_intensity(prev_data, x + 1, y, width, prev_channels);
                (curr_right - prev_right) - diff
            } else {
                diff
            };

            let dy = if y + 1 < height {
                let curr_below = pixel_intensity(curr_data, x, y + 1, width, curr_channels);
                let prev_below = pixel_intensity(prev_data, x, y + 1, width, prev_channels);
                (curr_below - prev_below) - diff
            } else {
                diff
            };

            let idx = (y * width + x) * 2;
            flow_data[idx] = dx;
            flow_data[idx + 1] = dy;
        }
    }

    ImageTensor::new(flow_data, vec![height, width, 2])
        .expect("Flow field dimensions are computed correctly")
}

/// Compute channel-averaged intensity for a pixel at (x, y).
fn pixel_intensity(data: &[f32], x: usize, y: usize, width: usize, channels: usize) -> f32 {
    let base_idx = (y * width + x) * channels;
    if channels == 0 || base_idx >= data.len() {
        return 0.0;
    }
    let end_idx = (base_idx + channels).min(data.len());
    let sum: f32 = data[base_idx..end_idx].iter().sum();
    sum / channels as f32
}

/// Blend two flow fields using temporal smoothing.
///
/// `result = (1 - alpha) * new_flow + alpha * prev_flow`
///
/// where `alpha` is the smoothing factor.
fn blend_flow_fields(
    new_flow: &ImageTensor,
    prev_flow: &ImageTensor,
    smoothing_factor: f32,
) -> ImageTensor {
    let new_data = new_flow.data();
    let prev_data = prev_flow.data();

    // If shapes don't match (e.g., first tracked frame), just return new flow.
    if new_data.len() != prev_data.len() {
        return new_flow.clone();
    }

    let alpha = smoothing_factor;
    let one_minus_alpha = 1.0 - alpha;

    let blended: Vec<f32> = new_data
        .iter()
        .zip(prev_data.iter())
        .map(|(&n, &p)| one_minus_alpha * n + alpha * p)
        .collect();

    ImageTensor::new(blended, new_flow.shape().to_vec())
        .expect("Blended flow field has same shape as input")
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to create a simple grayscale image tensor [H, W].
    fn grayscale_image(height: usize, width: usize, value: f32) -> ImageTensor {
        ImageTensor::new(vec![value; height * width], vec![height, width]).unwrap()
    }

    /// Helper to create an RGB image tensor [C, H, W].
    fn rgb_image(height: usize, width: usize, value: f32) -> ImageTensor {
        ImageTensor::new(vec![value; 3 * height * width], vec![3, height, width]).unwrap()
    }

    fn handler_from(image: ImageTensor) -> VNRequestHandler {
        VNRequestHandler::new(image).unwrap()
    }

    // ─── VNGenerateOpticalFlowRequest Tests ─────────────────────────────────

    #[test]
    fn test_generate_flow_first_frame_empty() {
        let image = grayscale_image(64, 64, 0.5);
        let handler = handler_from(image);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_generate_flow_second_frame_produces_observation() {
        let frame1 = grayscale_image(32, 32, 0.3);
        let frame2 = grayscale_image(32, 32, 0.7);

        let handler1 = handler_from(frame1);
        let handler2 = handler_from(frame2);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&handler1).unwrap();
        assert!(request.results().is_empty());

        request.execute(&handler2).unwrap();
        assert_eq!(request.results().len(), 1);

        let obs = &request.results()[0];
        assert_eq!(obs.confidence, 1.0);
        match &obs.payload {
            ObservationPayload::OpticalFlow { flow_field } => {
                assert_eq!(flow_field.shape(), &[32, 32, 2]);
            }
            _ => panic!("Expected OpticalFlow payload"),
        }
    }

    #[test]
    fn test_generate_flow_shape_mismatch_error() {
        let frame1 = grayscale_image(32, 32, 0.5);
        let frame2 = grayscale_image(64, 64, 0.5);

        let handler1 = handler_from(frame1);
        let handler2 = handler_from(frame2);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&handler1).unwrap();

        let result = request.execute(&handler2);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert!(operation.contains("VNGenerateOpticalFlowRequest"));
                assert!(message.contains("(32, 32)"));
                assert!(message.contains("(64, 64)"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_generate_flow_identical_frames_zero_flow() {
        let frame = grayscale_image(16, 16, 0.5);
        let handler1 = handler_from(frame.clone());
        let handler2 = handler_from(frame);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();

        let obs = &request.results()[0];
        match &obs.payload {
            ObservationPayload::OpticalFlow { flow_field } => {
                // Identical frames should produce zero flow.
                for &val in flow_field.data() {
                    assert_eq!(val, 0.0, "Expected zero flow for identical frames");
                }
            }
            _ => panic!("Expected OpticalFlow payload"),
        }
    }

    #[test]
    fn test_generate_flow_rgb_image() {
        let frame1 = rgb_image(24, 24, 0.2);
        let frame2 = rgb_image(24, 24, 0.8);

        let handler1 = handler_from(frame1);
        let handler2 = handler_from(frame2);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();

        assert_eq!(request.results().len(), 1);
        match &request.results()[0].payload {
            ObservationPayload::OpticalFlow { flow_field } => {
                assert_eq!(flow_field.shape(), &[24, 24, 2]);
            }
            _ => panic!("Expected OpticalFlow payload"),
        }
    }

    #[test]
    fn test_generate_flow_consecutive_frames() {
        let frame1 = grayscale_image(16, 16, 0.1);
        let frame2 = grayscale_image(16, 16, 0.5);
        let frame3 = grayscale_image(16, 16, 0.9);

        let h1 = handler_from(frame1);
        let h2 = handler_from(frame2);
        let h3 = handler_from(frame3);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&h1).unwrap(); // no output
        request.execute(&h2).unwrap(); // flow between frame1 and frame2
        assert_eq!(request.results().len(), 1);

        request.execute(&h3).unwrap(); // flow between frame2 and frame3
        assert_eq!(request.results().len(), 1); // previous results cleared
    }

    #[test]
    fn test_generate_flow_reset() {
        let frame = grayscale_image(16, 16, 0.5);
        let handler = handler_from(frame);

        let mut request = VNGenerateOpticalFlowRequest::new();
        request.execute(&handler).unwrap();

        request.reset();
        // After reset, should behave like first frame again.
        request.execute(&handler).unwrap();
        assert!(request.results().is_empty());
    }

    // ─── VNTrackOpticalFlowRequest Tests ────────────────────────────────────

    #[test]
    fn test_track_flow_first_frame_empty() {
        let image = grayscale_image(32, 32, 0.5);
        let handler = handler_from(image);

        let mut request = VNTrackOpticalFlowRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_track_flow_second_frame_produces_observation() {
        let frame1 = grayscale_image(20, 20, 0.3);
        let frame2 = grayscale_image(20, 20, 0.7);

        let handler1 = handler_from(frame1);
        let handler2 = handler_from(frame2);

        let mut request = VNTrackOpticalFlowRequest::new();
        request.execute(&handler1).unwrap();
        request.execute(&handler2).unwrap();

        assert_eq!(request.results().len(), 1);
        match &request.results()[0].payload {
            ObservationPayload::OpticalFlow { flow_field } => {
                assert_eq!(flow_field.shape(), &[20, 20, 2]);
            }
            _ => panic!("Expected OpticalFlow payload"),
        }
    }

    #[test]
    fn test_track_flow_shape_mismatch_error() {
        let frame1 = grayscale_image(32, 32, 0.5);
        let frame2 = grayscale_image(48, 48, 0.5);

        let handler1 = handler_from(frame1);
        let handler2 = handler_from(frame2);

        let mut request = VNTrackOpticalFlowRequest::new();
        request.execute(&handler1).unwrap();

        let result = request.execute(&handler2);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { operation, message } => {
                assert!(operation.contains("VNTrackOpticalFlowRequest"));
                assert!(message.contains("(32, 32)"));
                assert!(message.contains("(48, 48)"));
            }
            other => panic!("Expected ShapeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_track_flow_temporal_smoothing() {
        let frame1 = grayscale_image(16, 16, 0.0);
        let frame2 = grayscale_image(16, 16, 1.0);
        let frame3 = grayscale_image(16, 16, 0.0);

        let h1 = handler_from(frame1);
        let h2 = handler_from(frame2);
        let h3 = handler_from(frame3);

        let mut request = VNTrackOpticalFlowRequest::with_smoothing(0.5);
        request.execute(&h1).unwrap(); // store first frame
        request.execute(&h2).unwrap(); // first flow (no smoothing yet)
        request.execute(&h3).unwrap(); // smoothed with previous flow

        // Third frame should have observations
        assert_eq!(request.results().len(), 1);
        match &request.results()[0].payload {
            ObservationPayload::OpticalFlow { flow_field } => {
                assert_eq!(flow_field.shape(), &[16, 16, 2]);
            }
            _ => panic!("Expected OpticalFlow payload"),
        }
    }

    #[test]
    fn test_track_flow_reset() {
        let frame = grayscale_image(16, 16, 0.5);
        let handler = handler_from(frame);

        let mut request = VNTrackOpticalFlowRequest::new();
        request.execute(&handler).unwrap();

        request.reset();
        request.execute(&handler).unwrap();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_track_flow_default() {
        let request = VNTrackOpticalFlowRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_generate_flow_default() {
        let request = VNGenerateOpticalFlowRequest::default();
        assert!(request.results().is_empty());
    }

    // ─── Helper function tests ──────────────────────────────────────────────

    #[test]
    fn test_spatial_dimensions_2d() {
        assert_eq!(spatial_dimensions(&[64, 128]), (64, 128));
    }

    #[test]
    fn test_spatial_dimensions_3d_chw() {
        assert_eq!(spatial_dimensions(&[3, 64, 128]), (64, 128));
    }

    #[test]
    fn test_spatial_dimensions_3d_hwc() {
        // [H, W, C] where C is small
        assert_eq!(spatial_dimensions(&[64, 128, 3]), (64, 128));
    }

    #[test]
    fn test_spatial_dimensions_4d() {
        assert_eq!(spatial_dimensions(&[1, 3, 64, 128]), (64, 128));
    }
}
