//! Venus engine — symbolic spatial planner.
//!
//! The Venus engine orchestrates Liskov-compliant spatial entities and the
//! Killer Heuristic Planner for navigation. It maintains a collection of
//! tracked entities and provides path planning through the planner.

pub mod corridor;
pub mod entity;
pub mod planner;
pub mod spatial3d;

pub use corridor::{ray_aabb_intersect, Ray};
pub use entity::{
    Aabb, VeeNuxDynamicAgent, VeeNuxEntityType, VeeNuxGoalRegion, VeeNuxHazardZone,
    VeeNuxNavigablePath, VeeNuxSpatialEntity, VeeNuxStaticObstacle,
};
pub use planner::KillerHeuristicPlanner;
pub use spatial3d::{SpatialEntry, SpatialSystem3D};

use glam::Vec3;

use crate::error::PhiMlError;
use crate::phifly::flow_field::{FlowField, FlowVectorState};

/// Venus symbolic spatial planner engine.
///
/// Orchestrates a collection of spatial entities and a killer heuristic planner
/// for navigation path selection.
#[derive(Debug)]
pub struct VenusEngine {
    /// Tracked spatial entities.
    pub(crate) entities: Vec<Box<dyn VeeNuxSpatialEntity>>,
    /// Killer heuristic planner for path pruning.
    pub(crate) planner: KillerHeuristicPlanner,
}

impl VenusEngine {
    /// Create a new Venus engine with an empty entity list and default planner.
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            planner: KillerHeuristicPlanner::new(),
        }
    }

    /// Create a new VenusEngineBuilder with default configuration.
    pub fn builder() -> VenusEngineBuilder {
        VenusEngineBuilder::new()
    }

    /// Add an entity to the engine.
    pub fn add_entity(&mut self, entity: Box<dyn VeeNuxSpatialEntity>) {
        self.entities.push(entity);
    }

    /// Remove an entity by identifier. Returns `true` if an entity was removed.
    pub fn remove_entity(&mut self, id: &str) -> bool {
        let len_before = self.entities.len();
        self.entities.retain(|e| e.identifier() != id);
        self.entities.len() < len_before
    }

    /// Update all entities by advancing time by `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        for entity in &mut self.entities {
            entity.refine_state(dt);
        }
    }

    /// Get a reference to all tracked entities.
    pub fn get_entities(&self) -> &[Box<dyn VeeNuxSpatialEntity>] {
        &self.entities
    }

    /// Plan a path from the current position toward a target, avoiding obstacles.
    ///
    /// Collects obstacle bounding boxes from StaticObstacle and HazardZone entities
    /// and delegates to the killer heuristic planner for corridor selection.
    /// GoalRegion entities bias path selection toward the goal (closest to target wins).
    pub fn plan_path(&self, candidates: &[Vec3], target: Vec3) -> Vec3 {
        let obstacles: Vec<Aabb> = self
            .entities
            .iter()
            .filter(|e| {
                matches!(
                    e.semantic_type(),
                    VeeNuxEntityType::StaticObstacle | VeeNuxEntityType::HazardZone
                )
            })
            .map(|e| e.bounding_box())
            .collect();

        self.planner
            .find_safest_corridor(candidates, target, &obstacles)
    }

    /// Process a flow field grid, discovering new entities from high-resonance cells
    /// and refining existing tracked entities.
    ///
    /// For each cell in the flow field:
    /// - If an entity with identifier `"flow_discovery_{idx}"` already exists, refine it.
    /// - If no entity exists and the cell's resonance exceeds 0.75, discover a new
    ///   `VeeNuxStaticObstacle` at the cell's position.
    pub fn process_flow_grid(&mut self, flow_field: &FlowField, dt: f32) {
        for (idx, vector) in flow_field.vectors.iter().enumerate() {
            let resonance = Self::flow_state_to_resonance(vector.state);
            let entity_id = format!("flow_discovery_{}", idx);

            if let Some(entity) = self
                .entities
                .iter_mut()
                .find(|e| e.identifier() == entity_id)
            {
                entity.refine_state(dt);
            } else if resonance > 0.75 {
                // Discover new entity from high-resonance flow cell
                let position = Vec3::new(vector.position.x, 0.0, vector.position.y);
                self.entities.push(Box::new(VeeNuxStaticObstacle::new(
                    entity_id,
                    position,
                    Vec3::splat(0.5),
                )));
            }
        }
    }

    /// Map a FlowVectorState to a resonance value in [0.0, 1.0].
    ///
    /// - `Critical` → 1.0
    /// - `Approaching(v)` → v
    /// - `MovingAway` → 0.3
    /// - `Stationary` → 0.0
    pub fn flow_state_to_resonance(state: FlowVectorState) -> f32 {
        match state {
            FlowVectorState::Critical => 1.0,
            FlowVectorState::Approaching(v) => v,
            FlowVectorState::MovingAway => 0.3,
            FlowVectorState::Stationary => 0.0,
        }
    }

    /// Get a reference to the planner.
    pub fn planner(&self) -> &KillerHeuristicPlanner {
        &self.planner
    }

    /// Get a mutable reference to the planner.
    pub fn planner_mut(&mut self) -> &mut KillerHeuristicPlanner {
        &mut self.planner
    }
}

impl Default for VenusEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for constructing a VenusEngine with validated configuration.
///
/// # Defaults
/// - `max_killers`: 8
/// - `kill_threshold`: 1.5
///
/// # Validation
/// - `max_killers` must be > 0
/// - `kill_threshold` must be > 0.0
#[derive(Debug, Clone)]
pub struct VenusEngineBuilder {
    max_killers: usize,
    kill_threshold: f32,
}

impl VenusEngineBuilder {
    /// Create a new builder with default values:
    /// - max_killers: 8
    /// - kill_threshold: 1.5
    pub fn new() -> Self {
        Self {
            max_killers: 8,
            kill_threshold: 1.5,
        }
    }

    /// Set the maximum number of killer coordinates to retain.
    pub fn max_killers(mut self, max: usize) -> Self {
        self.max_killers = max;
        self
    }

    /// Set the distance threshold for recording a collision as a killer coordinate.
    pub fn kill_threshold(mut self, threshold: f32) -> Self {
        self.kill_threshold = threshold;
        self
    }

    /// Build the VenusEngine, validating all configuration parameters.
    ///
    /// Returns `Err(PhiMlError::Config)` if:
    /// - `max_killers` is 0
    /// - `kill_threshold` is <= 0.0
    pub fn build(self) -> Result<VenusEngine, PhiMlError> {
        if self.max_killers == 0 {
            return Err(PhiMlError::Config {
                operation: "VenusEngineBuilder::build".to_string(),
                message: "max_killers must be > 0".to_string(),
            });
        }

        if self.kill_threshold <= 0.0 {
            return Err(PhiMlError::Config {
                operation: "VenusEngineBuilder::build".to_string(),
                message: format!("kill_threshold must be > 0.0, got {}", self.kill_threshold),
            });
        }

        let mut planner = KillerHeuristicPlanner::new();
        planner.max_killers = self.max_killers;
        planner.kill_threshold = self.kill_threshold;

        Ok(VenusEngine {
            entities: Vec::new(),
            planner,
        })
    }
}

impl Default for VenusEngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// VeeNuxSpatialEntity is not Send+Sync by default due to trait objects,
// but our concrete types are all Send+Sync.
// We implement Debug manually since Box<dyn VeeNuxSpatialEntity> doesn't auto-derive.
impl std::fmt::Debug for dyn VeeNuxSpatialEntity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VeeNuxSpatialEntity")
            .field("id", &self.identifier())
            .field("type", &self.semantic_type())
            .field("position", &self.position())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_venus_engine_add_remove() {
        let mut engine = VenusEngine::new();
        engine.add_entity(Box::new(VeeNuxStaticObstacle::new(
            "wall_1",
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::splat(0.5),
        )));
        engine.add_entity(Box::new(VeeNuxDynamicAgent::new(
            "drone_1",
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::splat(0.3),
            0.9,
        )));
        assert_eq!(engine.get_entities().len(), 2);

        assert!(engine.remove_entity("wall_1"));
        assert_eq!(engine.get_entities().len(), 1);
        assert!(!engine.remove_entity("nonexistent"));
    }

    #[test]
    fn test_venus_engine_update() {
        let mut engine = VenusEngine::new();
        engine.add_entity(Box::new(VeeNuxDynamicAgent::new(
            "agent_1",
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::splat(0.3),
            0.8,
        )));
        engine.update(1.0);
        let pos = engine.get_entities()[0].position();
        assert!((pos.x - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_venus_engine_plan_path() {
        let mut engine = VenusEngine::new();
        // Add an obstacle in the +X direction
        engine.add_entity(Box::new(VeeNuxStaticObstacle::new(
            "wall",
            Vec3::new(3.0, 0.0, 0.0),
            Vec3::splat(1.0),
        )));

        let candidates = vec![
            Vec3::new(1.0, 0.0, 0.0), // Blocked by wall
            Vec3::new(0.0, 0.0, 1.0), // Clear
        ];
        let target = Vec3::new(1.0, 0.0, 1.0);
        let result = engine.plan_path(&candidates, target);
        assert_eq!(result, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_venus_engine_builder_defaults() {
        let engine = VenusEngineBuilder::new().build().unwrap();
        assert_eq!(engine.planner.max_killers(), 8);
        assert!((engine.planner.kill_threshold() - 1.5).abs() < 1e-6);
        assert!(engine.get_entities().is_empty());
    }

    #[test]
    fn test_venus_engine_builder_custom() {
        let engine = VenusEngineBuilder::new()
            .max_killers(16)
            .kill_threshold(2.0)
            .build()
            .unwrap();
        assert_eq!(engine.planner.max_killers(), 16);
        assert!((engine.planner.kill_threshold() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_venus_engine_builder_zero_max_killers_fails() {
        let result = VenusEngineBuilder::new().max_killers(0).build();
        assert!(result.is_err());
        if let Err(PhiMlError::Config { operation, message }) = result {
            assert!(operation.contains("VenusEngineBuilder"));
            assert!(message.contains("max_killers"));
        }
    }

    #[test]
    fn test_venus_engine_builder_zero_threshold_fails() {
        let result = VenusEngineBuilder::new().kill_threshold(0.0).build();
        assert!(result.is_err());
    }

    #[test]
    fn test_venus_engine_builder_negative_threshold_fails() {
        let result = VenusEngineBuilder::new().kill_threshold(-1.0).build();
        assert!(result.is_err());
    }

    #[test]
    fn test_venus_engine_builder_via_engine() {
        let engine = VenusEngine::builder()
            .max_killers(4)
            .kill_threshold(3.0)
            .build()
            .unwrap();
        assert_eq!(engine.planner.max_killers(), 4);
    }

    #[test]
    fn test_flow_state_to_resonance_critical() {
        let r = VenusEngine::flow_state_to_resonance(
            crate::phifly::flow_field::FlowVectorState::Critical,
        );
        assert!((r - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_flow_state_to_resonance_approaching() {
        let r = VenusEngine::flow_state_to_resonance(
            crate::phifly::flow_field::FlowVectorState::Approaching(0.6),
        );
        assert!((r - 0.6).abs() < 1e-6);
    }

    #[test]
    fn test_flow_state_to_resonance_moving_away() {
        let r = VenusEngine::flow_state_to_resonance(
            crate::phifly::flow_field::FlowVectorState::MovingAway,
        );
        assert!((r - 0.3).abs() < 1e-6);
    }

    #[test]
    fn test_flow_state_to_resonance_stationary() {
        let r = VenusEngine::flow_state_to_resonance(
            crate::phifly::flow_field::FlowVectorState::Stationary,
        );
        assert!((r - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_process_flow_grid_discovers_entities() {
        use crate::phifly::flow_field::{FlowField, FlowVector, FlowVectorState};

        let mut engine = VenusEngine::new();
        assert_eq!(engine.get_entities().len(), 0);

        // Create a flow field with one Critical cell (resonance=1.0 > 0.75)
        // and one Stationary cell (resonance=0.0 <= 0.75)
        let flow_field = FlowField {
            width: 2,
            height: 1,
            vectors: vec![
                FlowVector {
                    position: glam::Vec2::new(3.0, 5.0),
                    velocity: 0.9,
                    state: FlowVectorState::Critical,
                    color: glam::Vec3::new(1.0, 0.0, 0.0),
                },
                FlowVector {
                    position: glam::Vec2::new(1.0, 2.0),
                    velocity: 0.0,
                    state: FlowVectorState::Stationary,
                    color: glam::Vec3::new(0.0, 0.0, 1.0),
                },
            ],
        };

        engine.process_flow_grid(&flow_field, 0.016);

        // Only the Critical cell should have spawned an entity
        assert_eq!(engine.get_entities().len(), 1);
        let entity = &engine.get_entities()[0];
        assert_eq!(entity.identifier(), "flow_discovery_0");
        // Position should be Vec3(position.x, 0.0, position.y)
        let pos = entity.position();
        assert!((pos.x - 3.0).abs() < 1e-6);
        assert!((pos.y - 0.0).abs() < 1e-6);
        assert!((pos.z - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_process_flow_grid_refines_existing_entities() {
        use crate::phifly::flow_field::{FlowField, FlowVector, FlowVectorState};

        let mut engine = VenusEngine::new();

        // Pre-add a dynamic agent with the expected flow_discovery id
        engine.add_entity(Box::new(VeeNuxDynamicAgent::new(
            "flow_discovery_0",
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::splat(0.3),
            0.9,
        )));

        let flow_field = FlowField {
            width: 1,
            height: 1,
            vectors: vec![FlowVector {
                position: glam::Vec2::new(3.0, 5.0),
                velocity: 0.9,
                state: FlowVectorState::Critical,
                color: glam::Vec3::new(1.0, 0.0, 0.0),
            }],
        };

        engine.process_flow_grid(&flow_field, 1.0);

        // Should NOT create a new entity (one already exists at index 0)
        assert_eq!(engine.get_entities().len(), 1);
        // The dynamic agent should have been refined (position advanced by velocity * dt)
        let pos = engine.get_entities()[0].position();
        assert!((pos.x - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_process_flow_grid_approaching_above_threshold() {
        use crate::phifly::flow_field::{FlowField, FlowVector, FlowVectorState};

        let mut engine = VenusEngine::new();

        // Approaching(0.8) has resonance 0.8 > 0.75, should discover
        let flow_field = FlowField {
            width: 1,
            height: 1,
            vectors: vec![FlowVector {
                position: glam::Vec2::new(2.0, 4.0),
                velocity: 0.8,
                state: FlowVectorState::Approaching(0.8),
                color: glam::Vec3::new(0.8, 0.0, 0.2),
            }],
        };

        engine.process_flow_grid(&flow_field, 0.016);
        assert_eq!(engine.get_entities().len(), 1);
        assert_eq!(engine.get_entities()[0].identifier(), "flow_discovery_0");
    }

    #[test]
    fn test_process_flow_grid_approaching_below_threshold() {
        use crate::phifly::flow_field::{FlowField, FlowVector, FlowVectorState};

        let mut engine = VenusEngine::new();

        // Approaching(0.5) has resonance 0.5 <= 0.75, should NOT discover
        let flow_field = FlowField {
            width: 1,
            height: 1,
            vectors: vec![FlowVector {
                position: glam::Vec2::new(2.0, 4.0),
                velocity: 0.5,
                state: FlowVectorState::Approaching(0.5),
                color: glam::Vec3::new(0.5, 0.0, 0.5),
            }],
        };

        engine.process_flow_grid(&flow_field, 0.016);
        assert_eq!(engine.get_entities().len(), 0);
    }
}
