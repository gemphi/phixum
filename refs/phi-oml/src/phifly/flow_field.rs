//! Flow field grid and velocity classification.
//!
//! The flow field represents a 2D grid of motion vectors, each classified
//! into discrete states based on velocity thresholds. Color mapping provides
//! visual feedback for each state.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Flow vector classification states.
///
/// Classifies motion vectors based on velocity thresholds:
/// - `Stationary`: velocity in [-0.1, 0.1]
/// - `MovingAway`: velocity < -0.1
/// - `Approaching(v)`: velocity in (0.1, 0.8]
/// - `Critical`: velocity > 0.8
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum FlowVectorState {
    /// No significant motion detected.
    Stationary,
    /// Object moving away from the observer.
    MovingAway,
    /// Object approaching with the given velocity magnitude.
    Approaching(f32),
    /// Object approaching at critical speed (collision imminent).
    Critical,
}

impl FlowVectorState {
    /// Returns an RGB color triplet for visualization of this flow state.
    ///
    /// Color mapping:
    /// - Stationary: (0.0, 0.0, 1.0) — blue
    /// - MovingAway: (0.2, 0.2, 0.8) — dim blue
    /// - Approaching(v): (v, 0.0, 1.0 - v) — blue-to-red gradient
    /// - Critical: (1.0, 0.0, 0.0) — red
    pub fn color_code(&self) -> (f32, f32, f32) {
        match self {
            FlowVectorState::Stationary => (0.0, 0.0, 1.0),
            FlowVectorState::MovingAway => (0.2, 0.2, 0.8),
            FlowVectorState::Approaching(v) => (*v, 0.0, 1.0 - *v),
            FlowVectorState::Critical => (1.0, 0.0, 0.0),
        }
    }
}

/// A single flow vector in the field.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FlowVector {
    /// Position in the flow field grid.
    pub position: Vec2,
    /// Scalar velocity (positive = approaching, negative = receding).
    pub velocity: f32,
    /// Classified state based on velocity thresholds.
    pub state: FlowVectorState,
    /// RGB color for visualization.
    pub color: Vec3,
}

/// Flow field grid containing classified motion vectors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowField {
    /// Grid width in cells.
    pub width: usize,
    /// Grid height in cells.
    pub height: usize,
    /// Flow vectors stored in row-major order.
    pub vectors: Vec<FlowVector>,
}

/// Classify a velocity value into a FlowVectorState.
///
/// Thresholds:
/// - velocity < -0.1 → MovingAway
/// - velocity > 0.8 → Critical
/// - velocity > 0.1 → Approaching(velocity)
/// - otherwise → Stationary
pub fn classify_velocity(velocity: f32) -> FlowVectorState {
    if velocity < -0.1 {
        FlowVectorState::MovingAway
    } else if velocity > 0.8 {
        FlowVectorState::Critical
    } else if velocity > 0.1 {
        FlowVectorState::Approaching(velocity)
    } else {
        FlowVectorState::Stationary
    }
}

/// Map a FlowVectorState to its corresponding RGB color.
///
/// Color mapping:
/// - Stationary: (0.0, 0.0, 1.0) — blue
/// - MovingAway: (0.2, 0.2, 0.8) — dim blue
/// - Approaching(v): (v, 0.0, 1.0-v) — red-blue gradient
/// - Critical: (1.0, 0.0, 0.0) — red
pub fn state_to_color(state: FlowVectorState) -> Vec3 {
    match state {
        FlowVectorState::Stationary => Vec3::new(0.0, 0.0, 1.0),
        FlowVectorState::MovingAway => Vec3::new(0.2, 0.2, 0.8),
        FlowVectorState::Approaching(v) => Vec3::new(v, 0.0, 1.0 - v),
        FlowVectorState::Critical => Vec3::new(1.0, 0.0, 0.0),
    }
}

impl FlowField {
    /// Create a new flow field with the given dimensions, initialized to stationary.
    pub fn new(width: usize, height: usize) -> Self {
        let count = width * height;
        let vectors = (0..count)
            .map(|i| {
                let x = (i % width) as f32;
                let y = (i / width) as f32;
                FlowVector {
                    position: Vec2::new(x, y),
                    velocity: 0.0,
                    state: FlowVectorState::Stationary,
                    color: state_to_color(FlowVectorState::Stationary),
                }
            })
            .collect();

        Self {
            width,
            height,
            vectors,
        }
    }

    /// Update a flow vector at the given grid position with a new velocity.
    ///
    /// Reclassifies the state and updates the color mapping.
    pub fn update_velocity(&mut self, x: usize, y: usize, velocity: f32) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            let state = classify_velocity(velocity);
            let color = state_to_color(state);
            self.vectors[idx].velocity = velocity;
            self.vectors[idx].state = state;
            self.vectors[idx].color = color;
        }
    }

    /// Get the flow vector at the given grid position.
    pub fn get(&self, x: usize, y: usize) -> Option<&FlowVector> {
        if x < self.width && y < self.height {
            Some(&self.vectors[y * self.width + x])
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_stationary() {
        assert_eq!(classify_velocity(0.0), FlowVectorState::Stationary);
        assert_eq!(classify_velocity(0.05), FlowVectorState::Stationary);
        assert_eq!(classify_velocity(-0.05), FlowVectorState::Stationary);
    }

    #[test]
    fn test_classify_moving_away() {
        assert_eq!(classify_velocity(-0.2), FlowVectorState::MovingAway);
        assert_eq!(classify_velocity(-1.0), FlowVectorState::MovingAway);
    }

    #[test]
    fn test_classify_approaching() {
        assert_eq!(classify_velocity(0.5), FlowVectorState::Approaching(0.5));
        assert_eq!(classify_velocity(0.2), FlowVectorState::Approaching(0.2));
    }

    #[test]
    fn test_classify_critical() {
        assert_eq!(classify_velocity(0.9), FlowVectorState::Critical);
        assert_eq!(classify_velocity(1.5), FlowVectorState::Critical);
    }

    #[test]
    fn test_color_stationary() {
        let color = state_to_color(FlowVectorState::Stationary);
        assert_eq!(color, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_color_moving_away() {
        let color = state_to_color(FlowVectorState::MovingAway);
        assert_eq!(color, Vec3::new(0.2, 0.2, 0.8));
    }

    #[test]
    fn test_color_approaching() {
        let color = state_to_color(FlowVectorState::Approaching(0.5));
        assert_eq!(color, Vec3::new(0.5, 0.0, 0.5));
    }

    #[test]
    fn test_color_critical() {
        let color = state_to_color(FlowVectorState::Critical);
        assert_eq!(color, Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_flow_field_new() {
        let field = FlowField::new(4, 4);
        assert_eq!(field.vectors.len(), 16);
        assert_eq!(field.width, 4);
        assert_eq!(field.height, 4);
    }

    #[test]
    fn test_flow_field_update() {
        let mut field = FlowField::new(4, 4);
        field.update_velocity(1, 1, 0.9);
        let v = field.get(1, 1).unwrap();
        assert_eq!(v.state, FlowVectorState::Critical);
        assert_eq!(v.color, Vec3::new(1.0, 0.0, 0.0));
    }

    // --- FlowVectorState::color_code tests ---

    #[test]
    fn test_color_code_stationary() {
        let state = FlowVectorState::Stationary;
        assert_eq!(state.color_code(), (0.0, 0.0, 1.0));
    }

    #[test]
    fn test_color_code_moving_away() {
        let state = FlowVectorState::MovingAway;
        assert_eq!(state.color_code(), (0.2, 0.2, 0.8));
    }

    #[test]
    fn test_color_code_approaching() {
        let state = FlowVectorState::Approaching(0.5);
        assert_eq!(state.color_code(), (0.5, 0.0, 0.5));
    }

    #[test]
    fn test_color_code_approaching_low() {
        let state = FlowVectorState::Approaching(0.2);
        let (r, g, b) = state.color_code();
        assert!((r - 0.2).abs() < f32::EPSILON);
        assert_eq!(g, 0.0);
        assert!((b - 0.8).abs() < f32::EPSILON);
    }

    #[test]
    fn test_color_code_critical() {
        let state = FlowVectorState::Critical;
        assert_eq!(state.color_code(), (1.0, 0.0, 0.0));
    }
}
