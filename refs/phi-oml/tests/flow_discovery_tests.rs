//! Property-based tests for VenusEngine flow-to-entity discovery.
//!
//! Feature: phi-ml-coreml-parity, Property 7: Flow-to-Entity Discovery Count Invariant

use glam::{Vec2, Vec3};
use phi_oml::phifly::flow_field::{FlowField, FlowVector, FlowVectorState};
use phi_oml::venus::{VenusEngine, VenusStaticObstacle};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate an arbitrary FlowVectorState.
fn arb_flow_vector_state() -> impl Strategy<Value = FlowVectorState> {
    prop_oneof![
        Just(FlowVectorState::Critical),
        (0.0f32..=1.0).prop_map(FlowVectorState::Approaching),
        Just(FlowVectorState::MovingAway),
        Just(FlowVectorState::Stationary),
    ]
}

/// Generate an arbitrary FlowVector.
fn arb_flow_vector() -> impl Strategy<Value = FlowVector> {
    (
        -100.0f32..100.0,
        -100.0f32..100.0,
        0.0f32..2.0,
        arb_flow_vector_state(),
        0.0f32..1.0,
        0.0f32..1.0,
        0.0f32..1.0,
    )
        .prop_map(|(px, py, velocity, state, r, g, b)| FlowVector {
            position: Vec2::new(px, py),
            velocity,
            state,
            color: Vec3::new(r, g, b),
        })
}

/// Generate a small FlowField with 2-5 vectors.
fn arb_flow_field() -> impl Strategy<Value = FlowField> {
    proptest::collection::vec(arb_flow_vector(), 2..=5).prop_map(|vectors| {
        let len = vectors.len();
        FlowField {
            width: len,
            height: 1,
            vectors,
        }
    })
}

/// Generate a number of initial entities (0-3 StaticObstacles with non-flow_discovery ids).
fn arb_initial_entities() -> impl Strategy<Value = Vec<(String, Vec3, Vec3)>> {
    let entity = (
        "[a-z]{4,8}".prop_map(|s| format!("obstacle_{}", s)),
        (-50.0f32..50.0, -50.0f32..50.0, -50.0f32..50.0).prop_map(|(x, y, z)| Vec3::new(x, y, z)),
        (0.1f32..2.0, 0.1f32..2.0, 0.1f32..2.0).prop_map(|(x, y, z)| Vec3::new(x, y, z)),
    );
    proptest::collection::vec(entity, 0..=3)
}

// ─── Property 7: Flow-to-Entity Discovery Count Invariant ───────────────────
// Feature: phi-ml-coreml-parity, Property 7: Flow-to-Entity Discovery Count Invariant
//
// **Validates: Requirements 4.2, 4.5**
//
// Given a VenusEngine with N pre-existing entities (none using "flow_discovery_" ids)
// and an arbitrary FlowField, after calling process_flow_grid:
//   post_count == N + (number of cells where resonance > 0.75 AND no entity
//                      with id "flow_discovery_{idx}" existed prior)

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn prop_flow_discovery_count_invariant(
        initial_entities in arb_initial_entities(),
        flow_field in arb_flow_field(),
    ) {
        // Build engine with initial entities (none have "flow_discovery_" prefix)
        let mut engine = VenusEngine::new();
        for (id, position, half_extents) in &initial_entities {
            engine.add_entity(Box::new(VenusStaticObstacle::new(
                id.clone(),
                *position,
                *half_extents,
            )));
        }

        let initial_count = engine.get_entities().len();

        // Compute expected number of new discoveries:
        // cells where resonance > 0.75 AND no prior entity with "flow_discovery_{idx}" id
        let expected_new = flow_field
            .vectors
            .iter()
            .enumerate()
            .filter(|(idx, vector)| {
                let resonance = VenusEngine::flow_state_to_resonance(vector.state);
                let entity_id = format!("flow_discovery_{}", idx);
                let already_exists = engine
                    .get_entities()
                    .iter()
                    .any(|e| e.identifier() == entity_id);
                resonance > 0.75 && !already_exists
            })
            .count();

        // Process the flow grid
        engine.process_flow_grid(&flow_field, 0.016);

        let post_count = engine.get_entities().len();

        // Assert the count invariant
        prop_assert_eq!(
            post_count,
            initial_count + expected_new,
            "Entity count mismatch: initial={}, expected_new={}, post_count={}, \
             flow_field_len={}",
            initial_count,
            expected_new,
            post_count,
            flow_field.vectors.len()
        );
    }
}
