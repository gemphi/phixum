//! ActiveVision trait — the PhiFly engine's primary interface.
//!
//! Defines the active vision protocol for micro-jitter parallax extraction
//! and saccadic eye movements.

use glam::Vec2;

/// Active vision trait — the PhiFly engine's primary interface.
///
/// Implementors provide micro-jitter for parallax extraction and saccadic
/// eye movements toward targets of interest.
pub trait ActiveVision {
    /// Generate micro-jitter for parallax extraction.
    ///
    /// Returns a small 2D offset vector representing the jitter displacement
    /// applied to the current gaze direction. This enables depth estimation
    /// through motion parallax.
    fn twitch(&mut self) -> Vec2;

    /// Execute a saccade (large eye movement) toward a target.
    ///
    /// Saccades reorient the foveal region toward the highest-priority
    /// target identified by the flow field analysis.
    fn saccade(&mut self);
}
