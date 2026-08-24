//! VeeNux spatial entity trait and concrete types.
//!
//! The `VeeNuxSpatialEntity` trait defines the protocol for all entities tracked by the
//! VeeNux symbolic spatial planner. Concrete types implement Liskov-compliant substitutability,
//! meaning any subtype can replace the base trait reference without altering correctness.

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Semantic classification of VeeNux entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum VeeNuxEntityType {
    /// A fixed obstacle that does not move.
    StaticObstacle,
    /// A dynamic agent that moves through the environment.
    DynamicAgent,
    /// A navigable corridor or path segment.
    NavigablePath,
    /// A target destination area that attracts path planning.
    GoalRegion,
    /// A dangerous area to avoid during path planning.
    HazardZone,
}

/// Axis-aligned bounding box for spatial queries.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Aabb {
    /// Minimum corner of the bounding box.
    pub min: Vec3,
    /// Maximum corner of the bounding box.
    pub max: Vec3,
}

impl Aabb {
    /// Create a new axis-aligned bounding box from min and max corners.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }
}

/// VeeNux spatial entity protocol (Liskov-compliant).
///
/// All entities tracked by the VeeNux engine implement this trait, enabling
/// polymorphic spatial queries and planning operations.
pub trait VeeNuxSpatialEntity {
    /// Unique identifier for this entity.
    fn identifier(&self) -> String;
    /// Current position in 3D space.
    fn position(&self) -> Vec3;
    /// Flow signature encoding motion direction and magnitude.
    fn flow_signature(&self) -> Vec2;
    /// Semantic type classification.
    fn semantic_type(&self) -> VeeNuxEntityType;
    /// Axis-aligned bounding box for collision queries.
    fn bounding_box(&self) -> Aabb;
    /// Refine the entity state by advancing time by `dt` seconds.
    fn refine_state(&mut self, dt: f32);
    /// Confidence level of the entity tracking (0.0 to 1.0).
    fn tracking_confidence(&self) -> f32;
}

/// A static obstacle with fixed position and full tracking confidence.
#[derive(Debug, Clone)]
pub struct VeeNuxStaticObstacle {
    /// Unique identifier.
    pub id: String,
    /// Fixed position in 3D space.
    pub position: Vec3,
    /// Half-extents for the bounding box.
    pub half_extents: Vec3,
}

impl VeeNuxStaticObstacle {
    /// Create a new static obstacle.
    pub fn new(id: impl Into<String>, position: Vec3, half_extents: Vec3) -> Self {
        Self {
            id: id.into(),
            position,
            half_extents,
        }
    }
}

impl VeeNuxSpatialEntity for VeeNuxStaticObstacle {
    fn identifier(&self) -> String {
        self.id.clone()
    }

    fn position(&self) -> Vec3 {
        self.position
    }

    fn flow_signature(&self) -> Vec2 {
        Vec2::ZERO
    }

    fn semantic_type(&self) -> VeeNuxEntityType {
        VeeNuxEntityType::StaticObstacle
    }

    fn bounding_box(&self) -> Aabb {
        Aabb {
            min: self.position - self.half_extents,
            max: self.position + self.half_extents,
        }
    }

    fn refine_state(&mut self, _dt: f32) {
        // Static obstacles do not move.
    }

    fn tracking_confidence(&self) -> f32 {
        1.0
    }
}

/// A dynamic agent that moves through the environment with velocity.
#[derive(Debug, Clone)]
pub struct VeeNuxDynamicAgent {
    /// Unique identifier.
    pub id: String,
    /// Current position in 3D space.
    pub position: Vec3,
    /// Velocity vector.
    pub velocity: Vec3,
    /// Half-extents for the bounding box.
    pub half_extents: Vec3,
    /// Tracking confidence (0.0 to 1.0).
    pub confidence: f32,
}

impl VeeNuxDynamicAgent {
    /// Create a new dynamic agent.
    pub fn new(
        id: impl Into<String>,
        position: Vec3,
        velocity: Vec3,
        half_extents: Vec3,
        confidence: f32,
    ) -> Self {
        Self {
            id: id.into(),
            position,
            velocity,
            half_extents,
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

impl VeeNuxSpatialEntity for VeeNuxDynamicAgent {
    fn identifier(&self) -> String {
        self.id.clone()
    }

    fn position(&self) -> Vec3 {
        self.position
    }

    fn flow_signature(&self) -> Vec2 {
        Vec2::new(self.velocity.x, self.velocity.z)
    }

    fn semantic_type(&self) -> VeeNuxEntityType {
        VeeNuxEntityType::DynamicAgent
    }

    fn bounding_box(&self) -> Aabb {
        Aabb {
            min: self.position - self.half_extents,
            max: self.position + self.half_extents,
        }
    }

    fn refine_state(&mut self, dt: f32) {
        self.position += self.velocity * dt;
    }

    fn tracking_confidence(&self) -> f32 {
        self.confidence
    }
}

/// A navigable corridor representing a passable path segment.
///
/// Confidence is derived from the corridor width — wider corridors are more
/// confidently navigable.
#[derive(Debug, Clone)]
pub struct VeeNuxNavigablePath {
    /// Unique identifier.
    pub id: String,
    /// Center position of the corridor.
    pub position: Vec3,
    /// Direction the corridor extends along (normalized).
    pub direction: Vec2,
    /// Width of the corridor.
    pub width: f32,
    /// Length of the corridor.
    pub length: f32,
}

impl VeeNuxNavigablePath {
    /// Create a new navigable path corridor.
    pub fn new(
        id: impl Into<String>,
        position: Vec3,
        direction: Vec2,
        width: f32,
        length: f32,
    ) -> Self {
        Self {
            id: id.into(),
            position,
            direction: direction.normalize_or_zero(),
            width,
            length,
        }
    }
}

impl VeeNuxSpatialEntity for VeeNuxNavigablePath {
    fn identifier(&self) -> String {
        self.id.clone()
    }

    fn position(&self) -> Vec3 {
        self.position
    }

    fn flow_signature(&self) -> Vec2 {
        self.direction
    }

    fn semantic_type(&self) -> VeeNuxEntityType {
        VeeNuxEntityType::NavigablePath
    }

    fn bounding_box(&self) -> Aabb {
        let half_width = self.width / 2.0;
        let half_length = self.length / 2.0;
        Aabb {
            min: self.position - Vec3::new(half_width, half_width, half_length),
            max: self.position + Vec3::new(half_width, half_width, half_length),
        }
    }

    fn refine_state(&mut self, _dt: f32) {
        // Navigable paths are static geometry.
    }

    fn tracking_confidence(&self) -> f32 {
        // Confidence based on width: wider corridors are more confidently navigable.
        // Normalize to [0, 1] using a sigmoid-like mapping with reference width of 2.0.
        (self.width / (self.width + 2.0)).clamp(0.0, 1.0)
    }
}

/// A target destination area that attracts path planning.
///
/// Goal regions are static entities representing destinations the planner
/// should bias paths toward.
#[derive(Debug, Clone)]
pub struct VeeNuxGoalRegion {
    /// Unique identifier.
    pub id: String,
    /// Center position of the goal region in 3D space.
    pub position: Vec3,
    /// Radius of the goal region.
    pub radius: f32,
    /// Tracking confidence (0.0 to 1.0).
    pub confidence: f32,
}

impl VeeNuxGoalRegion {
    /// Create a new goal region.
    pub fn new(id: impl Into<String>, position: Vec3, radius: f32, confidence: f32) -> Self {
        Self {
            id: id.into(),
            position,
            radius,
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

impl VeeNuxSpatialEntity for VeeNuxGoalRegion {
    fn identifier(&self) -> String {
        self.id.clone()
    }

    fn position(&self) -> Vec3 {
        self.position
    }

    fn flow_signature(&self) -> Vec2 {
        Vec2::ZERO
    }

    fn semantic_type(&self) -> VeeNuxEntityType {
        VeeNuxEntityType::GoalRegion
    }

    fn bounding_box(&self) -> Aabb {
        let extent = Vec3::splat(self.radius);
        Aabb {
            min: self.position - extent,
            max: self.position + extent,
        }
    }

    fn refine_state(&mut self, _dt: f32) {
        // Goal regions are static — no-op.
    }

    fn tracking_confidence(&self) -> f32 {
        self.confidence
    }
}

/// A dangerous area to avoid during path planning.
///
/// Hazard zones are static entities representing areas the planner should
/// route around.
#[derive(Debug, Clone)]
pub struct VeeNuxHazardZone {
    /// Unique identifier.
    pub id: String,
    /// Center position of the hazard zone in 3D space.
    pub position: Vec3,
    /// Half-extents defining the axis-aligned bounding box size.
    pub half_extents: Vec3,
    /// Severity level of the hazard (0.0 to 1.0).
    pub severity: f32,
    /// Tracking confidence (0.0 to 1.0).
    pub confidence: f32,
}

impl VeeNuxHazardZone {
    /// Create a new hazard zone.
    pub fn new(
        id: impl Into<String>,
        position: Vec3,
        half_extents: Vec3,
        severity: f32,
        confidence: f32,
    ) -> Self {
        Self {
            id: id.into(),
            position,
            half_extents,
            severity: severity.clamp(0.0, 1.0),
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

impl VeeNuxSpatialEntity for VeeNuxHazardZone {
    fn identifier(&self) -> String {
        self.id.clone()
    }

    fn position(&self) -> Vec3 {
        self.position
    }

    fn flow_signature(&self) -> Vec2 {
        Vec2::ZERO
    }

    fn semantic_type(&self) -> VeeNuxEntityType {
        VeeNuxEntityType::HazardZone
    }

    fn bounding_box(&self) -> Aabb {
        Aabb {
            min: self.position - self.half_extents,
            max: self.position + self.half_extents,
        }
    }

    fn refine_state(&mut self, _dt: f32) {
        // Hazard zones are static — no-op.
    }

    fn tracking_confidence(&self) -> f32 {
        self.confidence
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_static_obstacle_trait() {
        let obstacle =
            VeeNuxStaticObstacle::new("wall_1", Vec3::new(1.0, 0.0, 2.0), Vec3::new(0.5, 1.0, 0.5));
        assert_eq!(obstacle.identifier(), "wall_1");
        assert_eq!(obstacle.position(), Vec3::new(1.0, 0.0, 2.0));
        assert_eq!(obstacle.flow_signature(), Vec2::ZERO);
        assert_eq!(obstacle.semantic_type(), VeeNuxEntityType::StaticObstacle);
        assert_eq!(obstacle.tracking_confidence(), 1.0);

        let aabb = obstacle.bounding_box();
        assert_eq!(aabb.min, Vec3::new(0.5, -1.0, 1.5));
        assert_eq!(aabb.max, Vec3::new(1.5, 1.0, 2.5));
    }

    #[test]
    fn test_dynamic_agent_refine_state() {
        let mut agent = VeeNuxDynamicAgent::new(
            "drone_1",
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 2.0),
            Vec3::new(0.3, 0.3, 0.3),
            0.8,
        );
        assert_eq!(agent.position(), Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(agent.tracking_confidence(), 0.8);
        assert_eq!(agent.semantic_type(), VeeNuxEntityType::DynamicAgent);

        agent.refine_state(0.5);
        assert_eq!(agent.position(), Vec3::new(0.5, 1.0, 1.0));
    }

    #[test]
    fn test_navigable_path_confidence() {
        let path = VeeNuxNavigablePath::new(
            "corridor_1",
            Vec3::new(5.0, 0.0, 5.0),
            Vec2::new(1.0, 0.0),
            4.0,
            10.0,
        );
        assert_eq!(path.identifier(), "corridor_1");
        assert_eq!(path.semantic_type(), VeeNuxEntityType::NavigablePath);
        // width=4.0 => confidence = 4.0 / (4.0 + 2.0) = 0.6667
        let conf = path.tracking_confidence();
        assert!((conf - 0.6667).abs() < 0.001);
    }

    #[test]
    fn test_static_obstacle_refine_state_noop() {
        let mut obstacle = VeeNuxStaticObstacle::new("rock", Vec3::new(3.0, 0.0, 3.0), Vec3::ONE);
        let pos_before = obstacle.position();
        obstacle.refine_state(1.0);
        assert_eq!(obstacle.position(), pos_before);
    }

    #[test]
    fn test_dynamic_agent_flow_signature() {
        let agent = VeeNuxDynamicAgent::new(
            "car_1",
            Vec3::ZERO,
            Vec3::new(2.0, 0.5, -1.0),
            Vec3::splat(0.5),
            0.9,
        );
        // flow_signature uses x and z components of velocity
        assert_eq!(agent.flow_signature(), Vec2::new(2.0, -1.0));
    }

    #[test]
    fn test_goal_region_trait() {
        let goal = VeeNuxGoalRegion::new("goal_1", Vec3::new(10.0, 0.0, 10.0), 3.0, 0.95);
        assert_eq!(goal.identifier(), "goal_1");
        assert_eq!(goal.position(), Vec3::new(10.0, 0.0, 10.0));
        assert_eq!(goal.flow_signature(), Vec2::ZERO);
        assert_eq!(goal.semantic_type(), VeeNuxEntityType::GoalRegion);
        assert_eq!(goal.tracking_confidence(), 0.95);

        let aabb = goal.bounding_box();
        assert_eq!(aabb.min, Vec3::new(7.0, -3.0, 7.0));
        assert_eq!(aabb.max, Vec3::new(13.0, 3.0, 13.0));
    }

    #[test]
    fn test_goal_region_refine_state_noop() {
        let mut goal = VeeNuxGoalRegion::new("goal_2", Vec3::new(5.0, 1.0, 5.0), 2.0, 0.8);
        let pos_before = goal.position();
        goal.refine_state(1.0);
        assert_eq!(goal.position(), pos_before);
        goal.refine_state(100.0);
        assert_eq!(goal.position(), pos_before);
    }

    #[test]
    fn test_goal_region_confidence_clamped() {
        let goal = VeeNuxGoalRegion::new("g", Vec3::ZERO, 1.0, 1.5);
        assert_eq!(goal.tracking_confidence(), 1.0);

        let goal2 = VeeNuxGoalRegion::new("g2", Vec3::ZERO, 1.0, -0.5);
        assert_eq!(goal2.tracking_confidence(), 0.0);
    }

    #[test]
    fn test_hazard_zone_trait() {
        let hazard = VeeNuxHazardZone::new(
            "hazard_1",
            Vec3::new(2.0, 0.0, 3.0),
            Vec3::new(1.0, 0.5, 1.5),
            0.8,
            0.9,
        );
        assert_eq!(hazard.identifier(), "hazard_1");
        assert_eq!(hazard.position(), Vec3::new(2.0, 0.0, 3.0));
        assert_eq!(hazard.flow_signature(), Vec2::ZERO);
        assert_eq!(hazard.semantic_type(), VeeNuxEntityType::HazardZone);
        assert_eq!(hazard.tracking_confidence(), 0.9);
        assert_eq!(hazard.severity, 0.8);

        let aabb = hazard.bounding_box();
        assert_eq!(aabb.min, Vec3::new(1.0, -0.5, 1.5));
        assert_eq!(aabb.max, Vec3::new(3.0, 0.5, 4.5));
    }

    #[test]
    fn test_hazard_zone_refine_state_noop() {
        let mut hazard =
            VeeNuxHazardZone::new("hazard_2", Vec3::new(4.0, 0.0, 4.0), Vec3::ONE, 0.5, 0.7);
        let pos_before = hazard.position();
        hazard.refine_state(1.0);
        assert_eq!(hazard.position(), pos_before);
        hazard.refine_state(50.0);
        assert_eq!(hazard.position(), pos_before);
    }

    #[test]
    fn test_hazard_zone_severity_and_confidence_clamped() {
        let hazard = VeeNuxHazardZone::new("h", Vec3::ZERO, Vec3::ONE, 2.0, 1.5);
        assert_eq!(hazard.severity, 1.0);
        assert_eq!(hazard.tracking_confidence(), 1.0);

        let hazard2 = VeeNuxHazardZone::new("h2", Vec3::ZERO, Vec3::ONE, -1.0, -0.5);
        assert_eq!(hazard2.severity, 0.0);
        assert_eq!(hazard2.tracking_confidence(), 0.0);
    }
}
