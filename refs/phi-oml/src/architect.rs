//! Architect Loop — Venus↔PhiFly feedback mechanism.
//!
//! The Architect Loop bridges the Venus symbolic spatial planner and the PhiFly
//! active-vision resonance engine. It monitors entity tracking confidence from
//! Venus and writes foveal offset adjustments back to PhiFly when a high-confidence
//! dynamic agent is detected.

use glam::Vec2;

use crate::phifly::PhiFlyEngine;
use crate::veenux::entity::{VeeNuxEntityType, VeeNuxSpatialEntity};

/// The Architect Loop connecting Venus entity tracking to PhiFly foveal control.
///
/// When the highest-confidence dynamic agent exceeds the confidence threshold (0.5),
/// the loop computes a foveal offset directing PhiFly's attention toward that entity.
#[derive(Debug)]
pub struct ArchitectLoop {
    /// Confidence threshold for triggering foveal adjustment.
    pub confidence_threshold: f32,
}

impl ArchitectLoop {
    /// Create a new Architect Loop with the default confidence threshold of 0.5.
    pub fn new() -> Self {
        Self {
            confidence_threshold: 0.5,
        }
    }

    /// Create a new Architect Loop with a custom confidence threshold.
    pub fn with_threshold(threshold: f32) -> Self {
        Self {
            confidence_threshold: threshold,
        }
    }

    /// Execute the feedback loop: find the highest-confidence dynamic agent and,
    /// if its confidence exceeds the threshold, write a foveal offset to PhiFly.
    ///
    /// The foveal offset is the normalized direction from the current position
    /// (assumed origin) toward the tracked entity, projected onto the 2D plane.
    ///
    /// Returns `Some(offset)` if a foveal adjustment was made, `None` otherwise.
    pub fn feedback(
        &self,
        entities: &[Box<dyn VeeNuxSpatialEntity>],
        phifly: &mut PhiFlyEngine,
    ) -> Option<Vec2> {
        // Find the highest-confidence dynamic agent
        let best_agent = entities
            .iter()
            .filter(|e| e.semantic_type() == VeeNuxEntityType::DynamicAgent)
            .max_by(|a, b| {
                a.tracking_confidence()
                    .partial_cmp(&b.tracking_confidence())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

        if let Some(agent) = best_agent {
            if agent.tracking_confidence() > self.confidence_threshold {
                // Compute foveal offset: direction toward the tracked entity in 2D
                let pos = agent.position();
                let offset_3d = pos.normalize_or_zero();
                let foveal_offset = Vec2::new(offset_3d.x, offset_3d.z);
                let foveal_offset = foveal_offset.normalize_or_zero();

                // Write foveal offset to PhiFly engine
                phifly.jitter = foveal_offset * 0.1;

                return Some(foveal_offset);
            }
        }

        None
    }
}

impl Default for ArchitectLoop {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phifly::PhiFlyEngineBuilder;
    use crate::veenux::entity::{VeeNuxDynamicAgent, VeeNuxStaticObstacle};
    use glam::Vec3;

    #[test]
    fn test_feedback_with_high_confidence_agent() {
        let architect = ArchitectLoop::new();
        let mut phifly = PhiFlyEngineBuilder::new().build().unwrap();

        let entities: Vec<Box<dyn VeeNuxSpatialEntity>> = vec![Box::new(VeeNuxDynamicAgent::new(
            "agent_1",
            Vec3::new(5.0, 0.0, 5.0),
            Vec3::ZERO,
            Vec3::splat(0.3),
            0.8, // Above threshold
        ))];

        let result = architect.feedback(&entities, &mut phifly);
        assert!(result.is_some());
        let offset = result.unwrap();
        assert!(offset.length() > 0.0);
    }

    #[test]
    fn test_feedback_with_low_confidence_agent() {
        let architect = ArchitectLoop::new();
        let mut phifly = PhiFlyEngineBuilder::new().build().unwrap();

        let entities: Vec<Box<dyn VeeNuxSpatialEntity>> = vec![Box::new(VeeNuxDynamicAgent::new(
            "agent_1",
            Vec3::new(5.0, 0.0, 5.0),
            Vec3::ZERO,
            Vec3::splat(0.3),
            0.3, // Below threshold
        ))];

        let result = architect.feedback(&entities, &mut phifly);
        assert!(result.is_none());
    }

    #[test]
    fn test_feedback_no_dynamic_agents() {
        let architect = ArchitectLoop::new();
        let mut phifly = PhiFlyEngineBuilder::new().build().unwrap();

        let entities: Vec<Box<dyn VeeNuxSpatialEntity>> = vec![Box::new(VeeNuxStaticObstacle::new(
            "wall_1",
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::splat(0.5),
        ))];

        let result = architect.feedback(&entities, &mut phifly);
        assert!(result.is_none());
    }

    #[test]
    fn test_feedback_selects_highest_confidence() {
        let architect = ArchitectLoop::new();
        let mut phifly = PhiFlyEngineBuilder::new().build().unwrap();

        let entities: Vec<Box<dyn VeeNuxSpatialEntity>> = vec![
            Box::new(VeeNuxDynamicAgent::new(
                "agent_low",
                Vec3::new(-5.0, 0.0, 0.0),
                Vec3::ZERO,
                Vec3::splat(0.3),
                0.6,
            )),
            Box::new(VeeNuxDynamicAgent::new(
                "agent_high",
                Vec3::new(5.0, 0.0, 0.0),
                Vec3::ZERO,
                Vec3::splat(0.3),
                0.9,
            )),
        ];

        let result = architect.feedback(&entities, &mut phifly);
        assert!(result.is_some());
        let offset = result.unwrap();
        // Should point toward agent_high which is at +X
        assert!(offset.x > 0.0);
    }

    #[test]
    fn test_feedback_empty_entities() {
        let architect = ArchitectLoop::new();
        let mut phifly = PhiFlyEngineBuilder::new().build().unwrap();

        let entities: Vec<Box<dyn VeeNuxSpatialEntity>> = vec![];
        let result = architect.feedback(&entities, &mut phifly);
        assert!(result.is_none());
    }
}
