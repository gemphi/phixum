//! Property-based tests for SpatialSystem3D.
//!
//! Feature: phi-ml-coreml-parity, Property 3: Neighbor Query Correctness
//! Feature: phi-ml-coreml-parity, Property 4: Ray-Collision Ordering

use glam::Vec3;
use phi_oml::venus::{SpatialEntry, SpatialSystem3D};
use proptest::prelude::*;
use std::collections::HashSet;

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Compute ray-sphere intersection manually (reference implementation).
/// Returns the smallest non-negative t at which the ray hits the sphere,
/// or None if no intersection.
fn reference_ray_sphere_intersect(
    origin: Vec3,
    direction: Vec3,
    center: Vec3,
    radius: f32,
) -> Option<f32> {
    let oc = origin - center;
    let a = direction.dot(direction);
    let b = 2.0 * oc.dot(direction);
    let c = oc.dot(oc) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_disc = discriminant.sqrt();
    let t1 = (-b - sqrt_disc) / (2.0 * a);
    let t2 = (-b + sqrt_disc) / (2.0 * a);

    if t1 >= 0.0 {
        Some(t1)
    } else if t2 >= 0.0 {
        Some(t2)
    } else {
        None
    }
}

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a reasonable Vec3 position within bounds.
fn arb_position() -> impl Strategy<Value = Vec3> {
    (-50.0f32..50.0, -50.0f32..50.0, -50.0f32..50.0).prop_map(|(x, y, z)| Vec3::new(x, y, z))
}

/// Generate a non-zero direction vector.
fn arb_direction() -> impl Strategy<Value = Vec3> {
    // Generate components and ensure at least one is non-zero by adding a bias
    (-1.0f32..1.0, -1.0f32..1.0, 0.1f32..1.0).prop_map(|(x, y, z)| Vec3::new(x, y, z).normalize())
}

/// Generate a set of 2-5 spatial entries with unique IDs.
fn arb_entries() -> impl Strategy<Value = Vec<SpatialEntry>> {
    prop::collection::vec((arb_position(), 0.1f32..2.0), 2..=5).prop_map(|items| {
        items
            .into_iter()
            .enumerate()
            .map(|(i, (position, radius))| SpatialEntry {
                id: i as u64 + 1,
                position,
                radius,
            })
            .collect()
    })
}

/// Generate a Vec3 position in a wider range for neighbor query tests.
fn arb_vec3_wide() -> impl Strategy<Value = Vec3> {
    (
        -100.0f32..100.0f32,
        -100.0f32..100.0f32,
        -100.0f32..100.0f32,
    )
        .prop_map(|(x, y, z)| Vec3::new(x, y, z))
}

/// Generate a set of 1-10 spatial entries with unique IDs for neighbor query tests.
fn arb_neighbor_entries() -> impl Strategy<Value = Vec<SpatialEntry>> {
    (1usize..=10).prop_flat_map(|count| {
        proptest::collection::vec(arb_vec3_wide(), count).prop_map(|positions| {
            positions
                .into_iter()
                .enumerate()
                .map(|(i, position)| SpatialEntry {
                    id: i as u64,
                    position,
                    radius: 0.5,
                })
                .collect()
        })
    })
}

/// Generate a query radius in a reasonable range.
fn arb_query_radius() -> impl Strategy<Value = f32> {
    0.1f32..50.0f32
}

/// Generate a positive cell size for the spatial grid.
fn arb_cell_size() -> impl Strategy<Value = f32> {
    1.0f32..20.0f32
}

// ─── Property 3: Neighbor Query Correctness ─────────────────────────────────
// Feature: phi-ml-coreml-parity, Property 3: Neighbor Query Correctness
//
// **Validates: Requirements 2.3, 2.7**
//
// For any set of entities inserted into a SpatialSystem3D, and for any query
// position Q and positive radius R, the neighbor query SHALL return exactly
// those entities whose Euclidean distance from Q is less than or equal to R.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_neighbor_query_correctness(
        entries in arb_neighbor_entries(),
        query_pos in arb_vec3_wide(),
        radius in arb_query_radius(),
        cell_size in arb_cell_size(),
    ) {
        // Build the spatial system and insert all entries
        let mut system = SpatialSystem3D::new(cell_size).unwrap();
        for entry in &entries {
            system.insert(entry.clone());
        }

        // Perform the neighbor query
        let results = system.query_neighbors(query_pos, radius);
        let result_ids: HashSet<u64> = results.iter().map(|e| e.id).collect();

        // Compute expected results by brute-force: filter entries where distance <= radius
        let expected_ids: HashSet<u64> = entries
            .iter()
            .filter(|entry| (entry.position - query_pos).length() <= radius)
            .map(|entry| entry.id)
            .collect();

        // Assert the returned set matches the expected set
        prop_assert_eq!(
            result_ids,
            expected_ids,
            "Neighbor query mismatch: query_pos={:?}, radius={}, cell_size={}",
            query_pos,
            radius,
            cell_size
        );
    }
}

// ─── Property 4: Ray-Collision Ordering ─────────────────────────────────────
// Feature: phi-ml-coreml-parity, Property 4: Ray-Collision Ordering
//
// **Validates: Requirements 2.4**
//
// For any set of entities in a SpatialSystem3D and for any ray (origin + direction),
// if the ray intersects multiple entities, ray_cast SHALL return the entity with
// the smallest intersection distance.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_ray_cast_returns_closest_entity(
        entries in arb_entries(),
        origin in arb_position(),
        direction in arb_direction(),
    ) {
        let max_distance = 1000.0f32;
        let cell_size = 5.0f32;

        // Build the spatial system and insert all entries
        let mut system = SpatialSystem3D::new(cell_size).unwrap();
        for entry in &entries {
            system.insert(entry.clone());
        }

        // Normalize direction for the reference computation (ray_cast normalizes internally)
        let dir_normalized = direction.normalize_or_zero();
        if dir_normalized == Vec3::ZERO {
            // Skip degenerate case - zero direction should return None
            let result = system.ray_cast(origin, direction, max_distance);
            prop_assert!(result.is_none());
            return Ok(());
        }

        // Compute the expected closest hit using the reference implementation
        let mut expected_closest: Option<(u64, f32)> = None;
        for entry in &entries {
            if let Some(t) = reference_ray_sphere_intersect(
                origin,
                dir_normalized,
                entry.position,
                entry.radius,
            ) {
                if t >= 0.0 && t <= max_distance {
                    match expected_closest {
                        Some((_, best_t)) if t < best_t => {
                            expected_closest = Some((entry.id, t));
                        }
                        None => {
                            expected_closest = Some((entry.id, t));
                        }
                        _ => {}
                    }
                }
            }
        }

        // Call ray_cast on the system
        let actual = system.ray_cast(origin, direction, max_distance);

        match (expected_closest, actual) {
            (None, None) => {
                // Both agree: no intersection. Good.
            }
            (Some((expected_id, expected_t)), Some((actual_id, actual_t))) => {
                // The returned entity should be the closest one.
                // Allow small floating-point tolerance for distance comparison.
                let tolerance = 1e-3;

                // Verify the actual distance is close to the expected closest distance
                prop_assert!(
                    (actual_t - expected_t).abs() < tolerance,
                    "Distance mismatch: expected t={} (id={}), got t={} (id={})",
                    expected_t, expected_id, actual_t, actual_id
                );

                // If distances are essentially equal (within tolerance), either entity is acceptable
                // (tie-breaking is implementation-defined)
                if (actual_t - expected_t).abs() >= tolerance {
                    prop_assert_eq!(
                        actual_id, expected_id,
                        "Expected closest entity id={} at t={}, got id={} at t={}",
                        expected_id, expected_t, actual_id, actual_t
                    );
                }

                // Additionally verify: no other entity has a closer valid intersection
                for entry in &entries {
                    if let Some(t) = reference_ray_sphere_intersect(
                        origin,
                        dir_normalized,
                        entry.position,
                        entry.radius,
                    ) {
                        if t >= 0.0 && t <= max_distance {
                            prop_assert!(
                                actual_t <= t + tolerance,
                                "ray_cast returned id={} at t={}, but entity id={} has closer t={}",
                                actual_id, actual_t, entry.id, t
                            );
                        }
                    }
                }
            }
            (Some((expected_id, expected_t)), None) => {
                prop_assert!(
                    false,
                    "Expected hit on entity id={} at t={}, but ray_cast returned None",
                    expected_id, expected_t
                );
            }
            (None, Some((actual_id, actual_t))) => {
                prop_assert!(
                    false,
                    "Expected no hit, but ray_cast returned id={} at t={}",
                    actual_id, actual_t
                );
            }
        }
    }
}
