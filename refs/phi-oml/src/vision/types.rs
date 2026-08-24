//! Shared data types for the vision ML module.
//!
//! Defines geometric primitives used across vision task models and the
//! Vision request pipeline: bounding boxes, landmark points, and face
//! landmark region collections.

use serde::{Deserialize, Serialize};

/// Normalized bounding box with values in [0.0, 1.0].
///
/// Represents a rectangular region in image coordinates where all values
/// are normalized to the image dimensions. Used by object detection,
/// face detection, and tracking requests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoundingBox {
    /// Center x coordinate, normalized to [0.0, 1.0].
    pub x: f32,
    /// Center y coordinate, normalized to [0.0, 1.0].
    pub y: f32,
    /// Width of the box, normalized to [0.0, 1.0].
    pub width: f32,
    /// Height of the box, normalized to [0.0, 1.0].
    pub height: f32,
}

impl BoundingBox {
    /// Creates a new bounding box with the given center coordinates and dimensions.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    /// Returns the area of the bounding box (width * height).
    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    /// Returns the minimum x coordinate (left edge).
    pub fn min_x(&self) -> f32 {
        self.x - self.width / 2.0
    }

    /// Returns the maximum x coordinate (right edge).
    pub fn max_x(&self) -> f32 {
        self.x + self.width / 2.0
    }

    /// Returns the minimum y coordinate (top edge).
    pub fn min_y(&self) -> f32 {
        self.y - self.height / 2.0
    }

    /// Returns the maximum y coordinate (bottom edge).
    pub fn max_y(&self) -> f32 {
        self.y + self.height / 2.0
    }

    /// Computes the Intersection over Union (IoU) with another bounding box.
    pub fn iou(&self, other: &BoundingBox) -> f32 {
        let x_overlap = (self.max_x().min(other.max_x()) - self.min_x().max(other.min_x())).max(0.0);
        let y_overlap = (self.max_y().min(other.max_y()) - self.min_y().max(other.min_y())).max(0.0);
        let intersection = x_overlap * y_overlap;
        let union = self.area() + other.area() - intersection;
        if union <= 0.0 {
            0.0
        } else {
            intersection / union
        }
    }
}

/// A 2D or 3D landmark point representing a detected anatomical or geometric landmark.
///
/// Used for face landmarks, body pose joints, and hand pose joints. The `z`
/// coordinate is optional and present only for 3D pose estimation results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandmarkPoint {
    /// X coordinate of the landmark.
    pub x: f32,
    /// Y coordinate of the landmark.
    pub y: f32,
    /// Optional Z coordinate for 3D landmarks.
    pub z: Option<f32>,
}

impl LandmarkPoint {
    /// Creates a new 2D landmark point.
    pub fn new_2d(x: f32, y: f32) -> Self {
        Self { x, y, z: None }
    }

    /// Creates a new 3D landmark point.
    pub fn new_3d(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z: Some(z) }
    }

    /// Returns `true` if this is a 3D landmark (has a z coordinate).
    pub fn is_3d(&self) -> bool {
        self.z.is_some()
    }

    /// Computes the Euclidean distance to another landmark point (2D only).
    pub fn distance_2d(&self, other: &LandmarkPoint) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Computes the Euclidean distance to another landmark point in 3D.
    /// Returns `None` if either point lacks a z coordinate.
    pub fn distance_3d(&self, other: &LandmarkPoint) -> Option<f32> {
        match (self.z, other.z) {
            (Some(z1), Some(z2)) => {
                let dx = self.x - other.x;
                let dy = self.y - other.y;
                let dz = z1 - z2;
                Some((dx * dx + dy * dy + dz * dz).sqrt())
            }
            _ => None,
        }
    }
}

/// Collection of facial landmark regions detected on a face.
///
/// Each region contains an ordered sequence of `LandmarkPoint` values tracing
/// the anatomical feature. Used by `VNDetectFaceLandmarksRequest` observations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceLandmarkSet {
    /// Landmark points tracing the left eye contour.
    pub left_eye: Vec<LandmarkPoint>,
    /// Landmark points tracing the right eye contour.
    pub right_eye: Vec<LandmarkPoint>,
    /// Landmark points along the nose ridge and tip.
    pub nose: Vec<LandmarkPoint>,
    /// Landmark points tracing the mouth contour.
    pub mouth: Vec<LandmarkPoint>,
    /// Landmark points along the jawline.
    pub jawline: Vec<LandmarkPoint>,
}

impl FaceLandmarkSet {
    /// Returns the total number of landmark points across all regions.
    pub fn total_points(&self) -> usize {
        self.left_eye.len()
            + self.right_eye.len()
            + self.nose.len()
            + self.mouth.len()
            + self.jawline.len()
    }

    /// Returns `true` if all landmark regions are empty.
    pub fn is_empty(&self) -> bool {
        self.total_points() == 0
    }
}
