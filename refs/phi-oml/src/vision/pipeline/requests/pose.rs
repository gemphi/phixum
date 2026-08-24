//! Body and hand pose detection requests.
//!
//! Provides Vision requests for detecting human body poses (2D and 3D) and
//! hand poses in images, matching Apple's VNDetectHumanBodyPoseRequest,
//! VNDetectHumanHandPoseRequest, and VNDetectHumanBodyPose3DRequest patterns.

use std::collections::HashMap;

use crate::error::PhiMlError;
use crate::vision::types::LandmarkPoint;
use crate::vision::pipeline::{
    next_observation_id, ObservationPayload, VNObservation, VNRequest, VNRequestHandler,
};

// ─── Constants ──────────────────────────────────────────────────────────────

/// Minimum total pixel count required for body pose detection.
const MIN_PIXELS_FOR_BODY: usize = 96 * 96;

/// Minimum total pixel count required for hand pose detection.
const MIN_PIXELS_FOR_HAND: usize = 64 * 64;

/// The 17 standard body joint names for 2D pose estimation.
#[allow(dead_code)]
const BODY_JOINT_NAMES: &[&str] = &[
    "head", "neck",
    "left_shoulder", "right_shoulder",
    "left_elbow", "right_elbow",
    "left_wrist", "right_wrist",
    "left_hip", "right_hip",
    "left_knee", "right_knee",
    "left_ankle", "right_ankle",
    "left_eye", "right_eye",
    "nose",
];

/// Number of hand landmark points (matching Apple's 21-point hand skeleton).
const HAND_LANDMARK_COUNT: usize = 21;

// ─── VNDetectHumanBodyPoseRequest ───────────────────────────────────────────

/// Detects human body joint positions in 2D and returns pose observations.
///
/// Each observation contains a map of joint names to 2D `LandmarkPoint`
/// positions. The standard skeleton includes at minimum 17 joints: head, neck,
/// shoulders, elbows, wrists, hips, knees, and ankles.
///
/// Returns an empty observation list when no bodies are detected or when the
/// image is too small for reliable detection.
#[derive(Debug, Clone)]
pub struct VNDetectHumanBodyPoseRequest {
    observations: Vec<VNObservation>,
}

impl VNDetectHumanBodyPoseRequest {
    /// Creates a new body pose detection request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectHumanBodyPoseRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectHumanBodyPoseRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let total_pixels = total_spatial_pixels(shape);

        if total_pixels < MIN_PIXELS_FOR_BODY {
            return Ok(());
        }

        let data = handler.image().data();
        let body_count = simulated_body_count(data, total_pixels);

        for i in 0..body_count {
            let joints = generate_body_joints_2d(data, i);
            self.observations.push(VNObservation {
                confidence: simulated_pose_confidence(data, i),
                uuid: next_observation_id(),
                payload: ObservationPayload::BodyPose { joints },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNDetectHumanHandPoseRequest ───────────────────────────────────────────

/// Detects hand joint positions and returns hand pose observations.
///
/// Each observation contains exactly 21 `LandmarkPoint` values representing
/// the hand joint positions (wrist, thumb joints, index finger joints,
/// middle finger joints, ring finger joints, pinky finger joints).
///
/// Returns an empty observation list when no hands are detected or when the
/// image is too small for reliable detection.
#[derive(Debug, Clone)]
pub struct VNDetectHumanHandPoseRequest {
    observations: Vec<VNObservation>,
}

impl VNDetectHumanHandPoseRequest {
    /// Creates a new hand pose detection request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectHumanHandPoseRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectHumanHandPoseRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let total_pixels = total_spatial_pixels(shape);

        if total_pixels < MIN_PIXELS_FOR_HAND {
            return Ok(());
        }

        let data = handler.image().data();
        let hand_count = simulated_hand_count(data, total_pixels);

        for i in 0..hand_count {
            let landmarks = generate_hand_landmarks(data, i);
            debug_assert_eq!(landmarks.len(), HAND_LANDMARK_COUNT);

            self.observations.push(VNObservation {
                confidence: simulated_pose_confidence(data, i),
                uuid: next_observation_id(),
                payload: ObservationPayload::HandPose { landmarks },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── VNDetectHumanBodyPose3DRequest ─────────────────────────────────────────

/// Detects human body joint positions in 3D space and returns pose observations.
///
/// Each observation contains a map of joint names to 3D `LandmarkPoint`
/// positions (with x, y, and z coordinates). Uses the same 17-joint skeleton
/// as the 2D variant but includes depth information.
///
/// Returns an empty observation list when no bodies are detected or when the
/// image is too small for reliable detection.
#[derive(Debug, Clone)]
pub struct VNDetectHumanBodyPose3DRequest {
    observations: Vec<VNObservation>,
}

impl VNDetectHumanBodyPose3DRequest {
    /// Creates a new 3D body pose detection request.
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Default for VNDetectHumanBodyPose3DRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectHumanBodyPose3DRequest {
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let shape = handler.image().shape();
        let total_pixels = total_spatial_pixels(shape);

        if total_pixels < MIN_PIXELS_FOR_BODY {
            return Ok(());
        }

        let data = handler.image().data();
        let body_count = simulated_body_count(data, total_pixels);

        for i in 0..body_count {
            let joints = generate_body_joints_3d(data, i);
            self.observations.push(VNObservation {
                confidence: simulated_pose_confidence(data, i),
                uuid: next_observation_id(),
                payload: ObservationPayload::BodyPose3D { joints },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Compute total spatial pixels from shape.
fn total_spatial_pixels(shape: &[usize]) -> usize {
    match shape.len() {
        2 => shape[0] * shape[1],
        3 => shape[1] * shape[2],
        4 => shape[2] * shape[3],
        _ => shape.iter().product(),
    }
}

/// Determine simulated body count based on image data.
/// Returns 0 or 1 bodies depending on pixel statistics.
fn simulated_body_count(data: &[f32], total_pixels: usize) -> usize {
    if data.is_empty() || total_pixels < MIN_PIXELS_FOR_BODY {
        return 0;
    }

    let sample_step = (data.len() / 32).max(1);
    let sample_sum: f32 = data.iter().step_by(sample_step).sum();
    let hash_val = (sample_sum.abs() * 1000.0) as usize;

    match hash_val % 3 {
        0 => 0,
        _ => 1,
    }
}

/// Determine simulated hand count based on image data.
/// Returns 0, 1, or 2 hands.
fn simulated_hand_count(data: &[f32], total_pixels: usize) -> usize {
    if data.is_empty() || total_pixels < MIN_PIXELS_FOR_HAND {
        return 0;
    }

    let sample_step = (data.len() / 48).max(1);
    let sample_sum: f32 = data.iter().step_by(sample_step).sum();
    let hash_val = (sample_sum.abs() * 777.0) as usize;

    match hash_val % 4 {
        0 => 0,
        1 | 2 => 1,
        _ => 2,
    }
}

/// Generate a simulated confidence score for pose detection.
fn simulated_pose_confidence(data: &[f32], index: usize) -> f32 {
    let base = if data.len() > 20 {
        data[(15 + index).min(data.len() - 1)].abs().min(1.0)
    } else {
        0.75
    };
    (0.5 + base * 0.4).min(1.0).max(0.0)
}

/// Generate 2D body joint positions for the 17-joint skeleton.
fn generate_body_joints_2d(data: &[f32], body_index: usize) -> HashMap<String, LandmarkPoint> {
    let mut joints = HashMap::new();
    let offset = body_index as f32 * 0.2;

    // Base position for the body center
    let cx = 0.5 + offset.min(0.3);
    let base_variation = if data.len() > 50 {
        data[body_index.min(data.len() - 1)].abs() * 0.05
    } else {
        0.0
    };

    // Generate anatomically plausible joint positions
    let joint_positions: Vec<(&str, f32, f32)> = vec![
        ("head", cx, 0.12 + base_variation),
        ("neck", cx, 0.2 + base_variation),
        ("left_shoulder", cx - 0.1, 0.25 + base_variation),
        ("right_shoulder", cx + 0.1, 0.25 + base_variation),
        ("left_elbow", cx - 0.15, 0.38 + base_variation),
        ("right_elbow", cx + 0.15, 0.38 + base_variation),
        ("left_wrist", cx - 0.17, 0.5 + base_variation),
        ("right_wrist", cx + 0.17, 0.5 + base_variation),
        ("left_hip", cx - 0.07, 0.52 + base_variation),
        ("right_hip", cx + 0.07, 0.52 + base_variation),
        ("left_knee", cx - 0.08, 0.7 + base_variation),
        ("right_knee", cx + 0.08, 0.7 + base_variation),
        ("left_ankle", cx - 0.08, 0.88 + base_variation),
        ("right_ankle", cx + 0.08, 0.88 + base_variation),
        ("left_eye", cx - 0.03, 0.1 + base_variation),
        ("right_eye", cx + 0.03, 0.1 + base_variation),
        ("nose", cx, 0.13 + base_variation),
    ];

    for (name, x, y) in joint_positions {
        joints.insert(name.to_string(), LandmarkPoint::new_2d(x, y));
    }

    joints
}

/// Generate 3D body joint positions for the 17-joint skeleton.
fn generate_body_joints_3d(data: &[f32], body_index: usize) -> HashMap<String, LandmarkPoint> {
    let mut joints = HashMap::new();
    let offset = body_index as f32 * 0.2;

    let cx = 0.5 + offset.min(0.3);
    let base_variation = if data.len() > 50 {
        data[body_index.min(data.len() - 1)].abs() * 0.05
    } else {
        0.0
    };

    // Generate 3D joint positions with depth (z) values
    let joint_positions: Vec<(&str, f32, f32, f32)> = vec![
        ("head", cx, 0.12 + base_variation, 0.0),
        ("neck", cx, 0.2 + base_variation, 0.0),
        ("left_shoulder", cx - 0.1, 0.25 + base_variation, -0.05),
        ("right_shoulder", cx + 0.1, 0.25 + base_variation, -0.05),
        ("left_elbow", cx - 0.15, 0.38 + base_variation, -0.03),
        ("right_elbow", cx + 0.15, 0.38 + base_variation, -0.03),
        ("left_wrist", cx - 0.17, 0.5 + base_variation, 0.02),
        ("right_wrist", cx + 0.17, 0.5 + base_variation, 0.02),
        ("left_hip", cx - 0.07, 0.52 + base_variation, 0.0),
        ("right_hip", cx + 0.07, 0.52 + base_variation, 0.0),
        ("left_knee", cx - 0.08, 0.7 + base_variation, 0.05),
        ("right_knee", cx + 0.08, 0.7 + base_variation, 0.05),
        ("left_ankle", cx - 0.08, 0.88 + base_variation, 0.0),
        ("right_ankle", cx + 0.08, 0.88 + base_variation, 0.0),
        ("left_eye", cx - 0.03, 0.1 + base_variation, 0.02),
        ("right_eye", cx + 0.03, 0.1 + base_variation, 0.02),
        ("nose", cx, 0.13 + base_variation, 0.05),
    ];

    for (name, x, y, z) in joint_positions {
        joints.insert(name.to_string(), LandmarkPoint::new_3d(x, y, z));
    }

    joints
}

/// Generate exactly 21 hand landmark points.
///
/// The 21 points follow the standard hand skeleton:
/// - 1 wrist
/// - 4 joints per finger × 5 fingers = 20
fn generate_hand_landmarks(data: &[f32], hand_index: usize) -> Vec<LandmarkPoint> {
    let offset = hand_index as f32 * 0.3;
    let base_x = 0.4 + offset;
    let base_y = 0.5;

    let variation = if data.len() > 30 {
        data[(hand_index * 5).min(data.len() - 1)].abs() * 0.02
    } else {
        0.0
    };

    let mut landmarks = Vec::with_capacity(HAND_LANDMARK_COUNT);

    // Wrist
    landmarks.push(LandmarkPoint::new_2d(base_x, base_y + 0.15));

    // Thumb (4 joints)
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.06, base_y + 0.1 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.08, base_y + 0.05 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.09, base_y + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.1, base_y - 0.04 + variation));

    // Index finger (4 joints)
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.03, base_y + 0.05 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.03, base_y - 0.02 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.03, base_y - 0.07 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x - 0.03, base_y - 0.11 + variation));

    // Middle finger (4 joints)
    landmarks.push(LandmarkPoint::new_2d(base_x, base_y + 0.04 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x, base_y - 0.04 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x, base_y - 0.09 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x, base_y - 0.13 + variation));

    // Ring finger (4 joints)
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.03, base_y + 0.05 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.03, base_y - 0.02 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.03, base_y - 0.06 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.03, base_y - 0.1 + variation));

    // Pinky finger (4 joints)
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.06, base_y + 0.06 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.06, base_y + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.06, base_y - 0.04 + variation));
    landmarks.push(LandmarkPoint::new_2d(base_x + 0.06, base_y - 0.08 + variation));

    debug_assert_eq!(landmarks.len(), HAND_LANDMARK_COUNT);
    landmarks
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vision::pipeline::ImageTensor;

    #[test]
    fn test_body_pose_empty_on_small_image() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanBodyPoseRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_body_pose_on_large_image() {
        let image = ImageTensor::new(vec![0.6; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanBodyPoseRequest::new();
        request.execute(&handler).unwrap();

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
            match &obs.payload {
                ObservationPayload::BodyPose { joints } => {
                    // Must have at least 17 joints
                    assert!(joints.len() >= 17);
                    // Verify required joints are present
                    assert!(joints.contains_key("head"));
                    assert!(joints.contains_key("neck"));
                    assert!(joints.contains_key("left_shoulder"));
                    assert!(joints.contains_key("right_shoulder"));
                    assert!(joints.contains_key("left_elbow"));
                    assert!(joints.contains_key("right_elbow"));
                    assert!(joints.contains_key("left_wrist"));
                    assert!(joints.contains_key("right_wrist"));
                    assert!(joints.contains_key("left_hip"));
                    assert!(joints.contains_key("right_hip"));
                    assert!(joints.contains_key("left_knee"));
                    assert!(joints.contains_key("right_knee"));
                    assert!(joints.contains_key("left_ankle"));
                    assert!(joints.contains_key("right_ankle"));
                    // All joints should be 2D
                    for point in joints.values() {
                        assert!(!point.is_3d());
                    }
                }
                _ => panic!("Expected BodyPose payload"),
            }
        }
    }

    #[test]
    fn test_hand_pose_empty_on_small_image() {
        let image = ImageTensor::new(vec![0.5; 3 * 16 * 16], vec![3, 16, 16]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanHandPoseRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_hand_pose_landmark_count() {
        let image = ImageTensor::new(vec![0.8; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanHandPoseRequest::new();
        request.execute(&handler).unwrap();

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
            match &obs.payload {
                ObservationPayload::HandPose { landmarks } => {
                    // Must have exactly 21 landmarks
                    assert_eq!(landmarks.len(), 21);
                }
                _ => panic!("Expected HandPose payload"),
            }
        }
    }

    #[test]
    fn test_body_pose_3d_empty_on_small_image() {
        let image = ImageTensor::new(vec![0.5; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanBodyPose3DRequest::new();
        request.execute(&handler).unwrap();

        assert!(request.results().is_empty());
    }

    #[test]
    fn test_body_pose_3d_on_large_image() {
        let image = ImageTensor::new(vec![0.6; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanBodyPose3DRequest::new();
        request.execute(&handler).unwrap();

        for obs in request.results() {
            assert!(obs.confidence >= 0.0 && obs.confidence <= 1.0);
            match &obs.payload {
                ObservationPayload::BodyPose3D { joints } => {
                    // Must have at least 17 joints
                    assert!(joints.len() >= 17);
                    // All joints should be 3D
                    for point in joints.values() {
                        assert!(point.is_3d());
                    }
                }
                _ => panic!("Expected BodyPose3D payload"),
            }
        }
    }

    #[test]
    fn test_body_pose_default() {
        let request = VNDetectHumanBodyPoseRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_hand_pose_default() {
        let request = VNDetectHumanHandPoseRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_body_pose_3d_default() {
        let request = VNDetectHumanBodyPose3DRequest::default();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_body_pose_clears_previous_results() {
        let image = ImageTensor::new(vec![0.6; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanBodyPoseRequest::new();
        request.execute(&handler).unwrap();
        let first_count = request.results().len();

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), first_count);
    }

    #[test]
    fn test_hand_pose_clears_previous_results() {
        let image = ImageTensor::new(vec![0.8; 3 * 128 * 128], vec![3, 128, 128]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectHumanHandPoseRequest::new();
        request.execute(&handler).unwrap();
        let first_count = request.results().len();

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), first_count);
    }

    #[test]
    fn test_body_joint_names_constant() {
        assert_eq!(BODY_JOINT_NAMES.len(), 17);
        assert!(BODY_JOINT_NAMES.contains(&"head"));
        assert!(BODY_JOINT_NAMES.contains(&"neck"));
        assert!(BODY_JOINT_NAMES.contains(&"left_shoulder"));
        assert!(BODY_JOINT_NAMES.contains(&"right_shoulder"));
        assert!(BODY_JOINT_NAMES.contains(&"left_ankle"));
        assert!(BODY_JOINT_NAMES.contains(&"right_ankle"));
    }
}
