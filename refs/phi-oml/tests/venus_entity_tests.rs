//! Property-based tests for Venus entity types (GoalRegion, HazardZone).
//!
//! Feature: phi-ml-coreml-parity, Property 5: Static Entity Position Invariant
//! Feature: phi-ml-coreml-parity, Property 6: Path Planning Respects Entity Semantics

use glam::Vec3;
use phi_ml::venus::{Aabb, VenusEngine, VenusGoalRegion, VenusHazardZone, VenusSpatialEntity};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an arbitrary Vec3 position.
fn arb_vec3() -> impl Strategy<Value = Vec3> {
    (-1000.0f32..1000.0, -1000.0f32..1000.0, -1000.0f32..1000.0)
        .prop_map(|(x, y, z)| Vec3::new(x, y, z))
}

/// Generate a positive time delta.
fn arb_dt() -> impl Strategy<Value = f32> {
    0.001f32..100.0
}

/// Generate a positive radius.
fn arb_radius() -> impl Strategy<Value = f32> {
    0.01f32..100.0
}

/// Generate a confidence value in [0, 1].
fn arb_confidence() -> impl Strategy<Value = f32> {
    0.0f32..=1.0
}

/// Generate a severity value in [0, 1].
fn arb_severity() -> impl Strategy<Value = f32> {
    0.0f32..=1.0
}

// ─── Property 5: Static Entity Position Invariant ───────────────────────────
// Feature: phi-ml-coreml-parity, Property 5: Static Entity Position Invariant
//
// **Validates: Requirements 3.4, 3.5**
//
// For any GoalRegion or HazardZone entity with an arbitrary position, calling
// refine_state(dt) with any positive time delta SHALL NOT change the entity's
// position. These entities are static by design.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_goal_region_position_unchanged_after_refine_state(
        position in arb_vec3(),
        radius in arb_radius(),
        confidence in arb_confidence(),
        dt in arb_dt(),
    ) {
        let mut goal = VenusGoalRegion::new("test_goal", position, radius, confidence);

        // Record position before refine_state
        let position_before = goal.position();

        // Call refine_state with arbitrary time delta
        goal.refine_state(dt);

        // Assert position is unchanged
        let position_after = goal.position();
        prop_assert_eq!(
            position_before, position_after,
            "GoalRegion position changed after refine_state({}): before={:?}, after={:?}",
            dt, position_before, position_after
        );
    }

    #[test]
    fn prop_hazard_zone_position_unchanged_after_refine_state(
        position in arb_vec3(),
        half_extents in arb_vec3().prop_map(|v| v.abs() + Vec3::splat(0.01)),
        severity in arb_severity(),
        confidence in arb_confidence(),
        dt in arb_dt(),
    ) {
        let mut hazard = VenusHazardZone::new(
            "test_hazard",
            position,
            half_extents,
            severity,
            confidence,
        );

        // Record position before refine_state
        let position_before = hazard.position();

        // Call refine_state with arbitrary time delta
        hazard.refine_state(dt);

        // Assert position is unchanged
        let position_after = hazard.position();
        prop_assert_eq!(
            position_before, position_after,
            "HazardZone position changed after refine_state({}): before={:?}, after={:?}",
            dt, position_before, position_after
        );
    }
}

// ─── Property 6: Path Planning Respects Entity Semantics ────────────────────
// Feature: phi-ml-coreml-parity, Property 6: Path Planning Respects Entity Semantics
//
// **Validates: Requirements 3.6, 3.7**
//
// For any VenusEngine with HazardZone and GoalRegion entities, plan_path SHALL:
// 1. Never select a candidate whose ray intersects the hazard zone bounding box
// 2. Among non-blocked candidates, select the one closest to the goal/target

/// Generate a Vec3 candidate position that is NOT at the origin (to avoid zero-direction).
fn arb_candidate() -> impl Strategy<Value = Vec3> {
    // Generate positions away from origin to ensure valid ray directions
    prop_oneof![
        (1.0f32..50.0, -50.0f32..50.0, -50.0f32..50.0).prop_map(|(x, y, z)| Vec3::new(x, y, z)),
        (-50.0f32..-1.0, -50.0f32..50.0, -50.0f32..50.0).prop_map(|(x, y, z)| Vec3::new(x, y, z)),
        (-50.0f32..50.0, 1.0f32..50.0, -50.0f32..50.0).prop_map(|(x, y, z)| Vec3::new(x, y, z)),
        (-50.0f32..50.0, -50.0f32..50.0, 1.0f32..50.0).prop_map(|(x, y, z)| Vec3::new(x, y, z)),
    ]
}

/// Generate a HazardZone positioned away from the origin so it doesn't trivially
/// block all candidates.
fn arb_hazard_zone() -> impl Strategy<Value = VenusHazardZone> {
    (
        // Position the hazard zone away from origin
        (5.0f32..30.0, -5.0f32..5.0, 5.0f32..30.0),
        // Half-extents (small enough to not cover everything)
        (0.5f32..3.0, 0.5f32..3.0, 0.5f32..3.0),
        // Severity
        0.1f32..1.0,
        // Confidence
        0.5f32..1.0,
    )
        .prop_map(|((px, py, pz), (hx, hy, hz), severity, confidence)| {
            VenusHazardZone::new(
                "test_hazard",
                Vec3::new(px, py, pz),
                Vec3::new(hx, hy, hz),
                severity,
                confidence,
            )
        })
}

/// Generate a GoalRegion positioned in a specific area.
fn arb_goal_region() -> impl Strategy<Value = VenusGoalRegion> {
    (
        (-30.0f32..30.0, -5.0f32..5.0, -30.0f32..30.0),
        1.0f32..5.0,
        0.5f32..1.0,
    )
        .prop_map(|((px, py, pz), radius, confidence)| {
            VenusGoalRegion::new("test_goal", Vec3::new(px, py, pz), radius, confidence)
        })
}

/// Simulate the ray-AABB intersection check used by the planner.
/// The planner casts a ray from Vec3::ZERO in the direction of the normalized candidate.
fn candidate_is_blocked_by_aabb(candidate: Vec3, aabb: &Aabb) -> bool {
    let direction = candidate.normalize_or_zero();
    if direction == Vec3::ZERO {
        return true; // Zero-direction candidates are skipped
    }
    let ray = phi_ml::venus::Ray::new(Vec3::ZERO, direction);
    phi_ml::venus::ray_aabb_intersect(&ray, aabb)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_path_planning_avoids_hazard_zone(
        candidates in proptest::collection::vec(arb_candidate(), 2..=5),
        hazard in arb_hazard_zone(),
        goal in arb_goal_region(),
    ) {
        // Set up engine with hazard zone and goal region
        let mut engine = VenusEngine::new();
        let hazard_aabb = hazard.bounding_box();
        engine.add_entity(Box::new(hazard));
        engine.add_entity(Box::new(goal.clone()));

        // Use the goal position as the target
        let target = goal.position();

        // Run plan_path
        let result = engine.plan_path(&candidates, target);

        // Determine which candidates are NOT blocked by the hazard
        let non_blocked: Vec<Vec3> = candidates
            .iter()
            .copied()
            .filter(|c| !candidate_is_blocked_by_aabb(*c, &hazard_aabb))
            .collect();

        if non_blocked.is_empty() {
            // All candidates blocked - planner returns fallback (normalized target)
            // Just verify it doesn't crash; the fallback is target.normalize_or_zero()
            let expected_fallback = target.normalize_or_zero();
            let diff = (result - expected_fallback).length();
            prop_assert!(
                diff < 1e-4,
                "When all candidates blocked, expected fallback {:?} but got {:?}",
                expected_fallback, result
            );
        } else {
            // Assert 1: Selected path does NOT intersect hazard bounding box
            let result_blocked = candidate_is_blocked_by_aabb(result, &hazard_aabb);
            prop_assert!(
                !result_blocked,
                "Selected path {:?} intersects hazard zone AABB {:?}",
                result, hazard_aabb
            );

            // Assert 2: Selected path is closest to goal among non-blocked candidates
            let result_dist = (result - target).length_squared();
            for &candidate in &non_blocked {
                let candidate_dist = (candidate - target).length_squared();
                prop_assert!(
                    result_dist <= candidate_dist + 1e-4,
                    "Selected path {:?} (dist²={}) is not closest to goal {:?}; \
                     candidate {:?} (dist²={}) is closer",
                    result, result_dist, target, candidate, candidate_dist
                );
            }
        }
    }
}
