//! Venus path planning example.
//!
//! Demonstrates creating a VenusEngine, adding obstacles and dynamic agents,
//! and planning a path that avoids obstacles using killer-heuristic pruning.

use phi_ml::venus::{VenusDynamicAgent, VenusEngine, VenusStaticObstacle};
// VenusSpatialEntity trait is accessed through trait objects returned by get_entities()

fn main() {
    // Create a Venus engine with default configuration
    let mut engine = VenusEngine::new();
    println!("Venus Engine created");

    // Add static obstacles (walls, pillars)
    engine.add_entity(Box::new(VenusStaticObstacle::new(
        "wall_north",
        glam::Vec3::new(0.0, 0.0, 5.0),
        glam::Vec3::new(3.0, 1.0, 0.5),
    )));
    engine.add_entity(Box::new(VenusStaticObstacle::new(
        "pillar_east",
        glam::Vec3::new(4.0, 0.0, 0.0),
        glam::Vec3::splat(0.8),
    )));
    engine.add_entity(Box::new(VenusStaticObstacle::new(
        "wall_south",
        glam::Vec3::new(0.0, 0.0, -5.0),
        glam::Vec3::new(3.0, 1.0, 0.5),
    )));

    // Add a dynamic agent (moving drone)
    engine.add_entity(Box::new(VenusDynamicAgent::new(
        "drone_1",
        glam::Vec3::new(2.0, 1.0, 2.0),
        glam::Vec3::new(-1.0, 0.0, 0.5),
        glam::Vec3::splat(0.4),
        0.85,
    )));

    println!("\nEntities registered: {}", engine.get_entities().len());
    for entity in engine.get_entities() {
        let pos = entity.position();
        println!(
            "  {} ({:?}): pos=({:.1}, {:.1}, {:.1}) confidence={:.2}",
            entity.identifier(),
            entity.semantic_type(),
            pos.x,
            pos.y,
            pos.z,
            entity.tracking_confidence()
        );
    }

    // Define candidate navigation directions
    let candidates = vec![
        glam::Vec3::new(1.0, 0.0, 0.0),  // East
        glam::Vec3::new(-1.0, 0.0, 0.0), // West
        glam::Vec3::new(0.0, 0.0, 1.0),  // North
        glam::Vec3::new(0.0, 0.0, -1.0), // South
        glam::Vec3::new(1.0, 0.0, 1.0),  // Northeast
        glam::Vec3::new(-1.0, 0.0, 1.0), // Northwest
    ];

    // Plan a path toward a target, avoiding obstacles
    let target = glam::Vec3::new(5.0, 0.0, 3.0);
    let safest = engine.plan_path(&candidates, target);
    println!("\nPath planning:");
    println!(
        "  Target: ({:.1}, {:.1}, {:.1})",
        target.x, target.y, target.z
    );
    println!(
        "  Safest direction: ({:.2}, {:.2}, {:.2})",
        safest.x, safest.y, safest.z
    );

    // Simulate time passing — dynamic agents move
    println!("\nSimulating 2 seconds...");
    engine.update(2.0);

    for entity in engine.get_entities() {
        let pos = entity.position();
        println!(
            "  {} now at ({:.1}, {:.1}, {:.1})",
            entity.identifier(),
            pos.x,
            pos.y,
            pos.z
        );
    }

    // Record a collision to demonstrate killer-heuristic memory
    let collision_point = glam::Vec3::new(4.0, 0.0, 0.0);
    engine.planner_mut().record_collision(collision_point, 1.0);
    println!(
        "\nRecorded collision at ({:.1}, {:.1}, {:.1})",
        collision_point.x, collision_point.y, collision_point.z
    );
    println!(
        "Killer coordinates stored: {}",
        engine.planner().killer_coordinates().len()
    );

    // Plan again — the killer heuristic should prune directions toward the collision
    let safest_after = engine.plan_path(&candidates, target);
    println!(
        "Safest direction after collision: ({:.2}, {:.2}, {:.2})",
        safest_after.x, safest_after.y, safest_after.z
    );
}
