//! Unit tests for CoreMlPrimitives initialization.
//!
//! Validates: Requirements 7.2, 7.4, 7.5

use glam::Vec3;
use phi_ml::primitives::CoreMlPrimitives;
use phi_ml::venus::VenusStaticObstacle;

#[test]
fn test_new_creates_empty_phitons() {
    let primitives = CoreMlPrimitives::new();
    assert!(
        primitives.phitons.is_empty(),
        "new() should create an empty phitons HashMap"
    );
}

#[test]
fn test_new_sets_gemgum_temporal_decay_to_095() {
    let primitives = CoreMlPrimitives::new();
    assert!(
        (primitives.gemgum.temporal_decay - 0.95).abs() < 1e-6,
        "new() should set gemgum.temporal_decay to 0.95, got {}",
        primitives.gemgum.temporal_decay
    );
}

#[test]
fn test_with_venus_sets_venus_field() {
    let mut venus = phi_ml::venus::VenusEngine::new();
    venus.add_entity(Box::new(VenusStaticObstacle::new(
        "test_wall",
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::splat(0.5),
    )));

    let primitives = CoreMlPrimitives::new().with_venus(venus);

    let entities = primitives.venus.get_entities();
    assert_eq!(
        entities.len(),
        1,
        "with_venus should set the venus field with the provided engine"
    );
    assert_eq!(entities[0].identifier(), "test_wall");
}
