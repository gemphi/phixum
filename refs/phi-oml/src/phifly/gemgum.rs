//! Gemgum — temporal decay adhesion and foveal weighting.
//!
//! The Gemgum layer provides temporal fusion between consecutive frames
//! and foveal attention weighting based on gaze direction.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Gemgum temporal fusion layer.
///
/// Manages temporal decay between frames and provides foveal weighting
/// for attention-based signal processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gemgum {
    /// Temporal decay factor in [0.0, 1.0].
    /// Higher values give more weight to previous state.
    pub temporal_decay: f32,
    /// Per-element weights for the fusion layer.
    pub weights: Vec<f32>,
    /// Previous frame state for temporal blending.
    pub previous_state: Vec<f32>,
}

impl Gemgum {
    /// Create a new Gemgum with the given temporal decay and capacity.
    pub fn new(temporal_decay: f32, capacity: usize) -> Self {
        Self {
            temporal_decay,
            weights: vec![1.0; capacity],
            previous_state: vec![0.0; capacity],
        }
    }

    /// Compute temporal decay adhesion between current and previous values.
    ///
    /// Formula: `current * (1.0 - temporal_decay) + previous * temporal_decay`
    pub fn temporal_decay_adhesion(&self, current: f32, previous: f32) -> f32 {
        current * (1.0 - self.temporal_decay) + previous * self.temporal_decay
    }

    /// Compute foveal weighting for a signal based on position and gaze direction.
    ///
    /// Formula: `signal * (normalize(pos).dot(normalize(direction)).max(0.0))^2`
    ///
    /// Returns 0.0 if either position or direction is zero-length.
    pub fn foveal_weighting(&self, signal: f32, pos: Vec3, direction: Vec3) -> f32 {
        let pos_norm = pos.normalize_or_zero();
        let dir_norm = direction.normalize_or_zero();

        if pos_norm == Vec3::ZERO || dir_norm == Vec3::ZERO {
            return 0.0;
        }

        let dot = pos_norm.dot(dir_norm).max(0.0);
        signal * dot * dot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temporal_decay_zero() {
        let gemgum = Gemgum::new(0.0, 1);
        let result = gemgum.temporal_decay_adhesion(1.0, 0.5);
        assert!((result - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_temporal_decay_one() {
        let gemgum = Gemgum::new(1.0, 1);
        let result = gemgum.temporal_decay_adhesion(1.0, 0.5);
        assert!((result - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_temporal_decay_half() {
        let gemgum = Gemgum::new(0.5, 1);
        let result = gemgum.temporal_decay_adhesion(1.0, 0.0);
        assert!((result - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_foveal_weighting_aligned() {
        let gemgum = Gemgum::new(0.1, 1);
        let signal = 2.0;
        let pos = Vec3::new(1.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let result = gemgum.foveal_weighting(signal, pos, direction);
        // dot = 1.0, so result = 2.0 * 1.0^2 = 2.0
        assert!((result - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_foveal_weighting_perpendicular() {
        let gemgum = Gemgum::new(0.1, 1);
        let signal = 2.0;
        let pos = Vec3::new(1.0, 0.0, 0.0);
        let direction = Vec3::new(0.0, 1.0, 0.0);
        let result = gemgum.foveal_weighting(signal, pos, direction);
        // dot = 0.0, so result = 0.0
        assert!(result.abs() < 1e-6);
    }

    #[test]
    fn test_foveal_weighting_zero_pos() {
        let gemgum = Gemgum::new(0.1, 1);
        let result = gemgum.foveal_weighting(2.0, Vec3::ZERO, Vec3::X);
        assert_eq!(result, 0.0);
    }
}
