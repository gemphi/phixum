//! Integration and unit tests for phi-ml core modules.
//!
//! Covers:
//! - Task 13.1: AOCSignal interference (Requirement 11.1)
//! - Task 13.2: Phiton resonance with known input pairs (Requirement 11.2)
//! - Task 13.3: FlowField velocity classification at threshold boundaries (Requirement 11.3)
//! - Task 13.4: KillerHeuristicPlanner recording and pruning (Requirement 11.4)
//! - Task 13.5: Full PhiFly step cycle integration test (Requirement 11.7)

use glam::Vec3;
use phi_ml::phifly::active_vision::ActiveVision;
use phi_ml::phifly::flow_field::{classify_velocity, FlowField, FlowVectorState};
use phi_ml::phifly::PhiFlyEngineBuilder;
use phi_ml::prelude::*;
use phi_ml::venus::{Aabb, KillerHeuristicPlanner};

// ─── Task 13.1: AOCSignal Interference Tests ────────────────────────────────
// Validates: Requirement 11.1

/// In-phase signals (phase difference = 0): resultant amplitude within ±0.0001
/// of the sum of amplitudes.
#[test]
fn test_aoc_in_phase_interference_sum_of_amplitudes() {
    let a = AOCSignal::new(0.0, 1.0);
    let b = AOCSignal::new(0.0, 2.0);
    let result = a.interfere(&b);
    let expected_amplitude = 1.0 + 2.0;
    assert!(
        (result.amplitude - expected_amplitude).abs() < 0.0001,
        "In-phase interference: expected amplitude {}, got {}",
        expected_amplitude,
        result.amplitude
    );
}

/// In-phase signals with different amplitudes.
#[test]
fn test_aoc_in_phase_interference_various_amplitudes() {
    let cases = [(0.5, 0.5), (3.0, 1.0), (0.1, 0.9), (10.0, 5.0)];
    for (amp_a, amp_b) in cases {
        let a = AOCSignal::new(0.0, amp_a);
        let b = AOCSignal::new(0.0, amp_b);
        let result = a.interfere(&b);
        let expected = amp_a + amp_b;
        assert!(
            (result.amplitude - expected).abs() < 0.0001,
            "In-phase ({}, {}): expected {}, got {}",
            amp_a,
            amp_b,
            expected,
            result.amplitude
        );
    }
}

/// In-phase signals at a non-zero shared phase.
#[test]
fn test_aoc_in_phase_interference_nonzero_phase() {
    let phase = 1.2;
    let a = AOCSignal::new(phase, 2.0);
    let b = AOCSignal::new(phase, 3.0);
    let result = a.interfere(&b);
    let expected_amplitude = 2.0 + 3.0;
    assert!(
        (result.amplitude - expected_amplitude).abs() < 0.0001,
        "In-phase at phase={}: expected amplitude {}, got {}",
        phase,
        expected_amplitude,
        result.amplitude
    );
}

/// Anti-phase signals (phase difference = π): resultant amplitude within ±0.0001
/// of the absolute difference of amplitudes.
#[test]
fn test_aoc_anti_phase_interference_difference_of_amplitudes() {
    let a = AOCSignal::new(0.0, 3.0);
    let b = AOCSignal::new(std::f32::consts::PI, 1.0);
    let result = a.interfere(&b);
    let expected_amplitude = (3.0 - 1.0_f32).abs();
    assert!(
        (result.amplitude - expected_amplitude).abs() < 0.0001,
        "Anti-phase interference: expected amplitude {}, got {}",
        expected_amplitude,
        result.amplitude
    );
}

/// Anti-phase signals with equal amplitudes should cancel out.
#[test]
fn test_aoc_anti_phase_equal_amplitudes_cancel() {
    let a = AOCSignal::new(0.0, 2.0);
    let b = AOCSignal::new(std::f32::consts::PI, 2.0);
    let result = a.interfere(&b);
    let expected_amplitude = 0.0;
    assert!(
        (result.amplitude - expected_amplitude).abs() < 0.0001,
        "Anti-phase equal amplitudes: expected amplitude {}, got {}",
        expected_amplitude,
        result.amplitude
    );
}

/// Anti-phase signals where b has larger amplitude.
#[test]
fn test_aoc_anti_phase_b_larger() {
    let a = AOCSignal::new(0.0, 1.0);
    let b = AOCSignal::new(std::f32::consts::PI, 4.0);
    let result = a.interfere(&b);
    let expected_amplitude = (4.0 - 1.0_f32).abs();
    assert!(
        (result.amplitude - expected_amplitude).abs() < 0.0001,
        "Anti-phase (b larger): expected amplitude {}, got {}",
        expected_amplitude,
        result.amplitude
    );
}

// ─── Task 13.2: Phiton Resonance Tests ──────────────────────────────────────
// Validates: Requirement 11.2

/// Phiton resonance with identity signal (1, 0): phase=atan2(0,1)=0,
/// encoded=(cos(0), sin(0))=(1,0), result = state * (1,0) = state.
/// Real component should equal state.phi.
#[test]
fn test_phiton_resonance_identity_signal() {
    let state = phical::qnt::PhiTon::new(0.7, 0.4);
    let signal = phical::qnt::PhiTon::new(1.0, 0.0);
    let result = calculate_resonance(&state, &signal);
    // phase = atan2(0, 1) = 0, encoded = (1, 0)
    // state.mul((1,0)) = (state.phi*1 - state.chi*0, state.phi*0 + state.chi*1) = (state.phi, state.chi)
    let expected = state.phi;
    assert!(
        (result - expected).abs() < 0.0001,
        "Identity signal: expected {}, got {}",
        expected,
        result
    );
}

/// Phiton resonance with orthogonal signal (0, 1): phase=atan2(1,0)=π/2,
/// encoded=(cos(π/2), sin(π/2))=(0,1).
/// state.mul((0,1)) = (state.phi*0 - state.chi*1, state.phi*1 + state.chi*0) = (-state.chi, state.phi)
/// Real component = -state.chi.
#[test]
fn test_phiton_resonance_orthogonal_signal() {
    let state = phical::qnt::PhiTon::new(0.5, 0.3);
    let signal = phical::qnt::PhiTon::new(0.0, 1.0);
    let result = calculate_resonance(&state, &signal);
    let expected = -state.chi;
    assert!(
        (result - expected).abs() < 0.0001,
        "Orthogonal signal: expected {}, got {}",
        expected,
        result
    );
}

/// Phiton resonance with signal (1, 1): phase=atan2(1,1)=π/4,
/// encoded=(cos(π/4), sin(π/4))=(√2/2, √2/2).
/// Complex mul: (state.phi * √2/2 - state.chi * √2/2, ...)
/// Real component = (state.phi - state.chi) * √2/2.
#[test]
fn test_phiton_resonance_diagonal_signal() {
    let state = phical::qnt::PhiTon::new(0.8, 0.2);
    let signal = phical::qnt::PhiTon::new(1.0, 1.0);
    let result = calculate_resonance(&state, &signal);

    let phase = (1.0_f64).atan2(1.0_f64); // π/4
    let cos_p = phase.cos();
    let sin_p = phase.sin();
    // Complex mul: (phi*cos - chi*sin, phi*sin + chi*cos)
    let expected = state.phi * cos_p - state.chi * sin_p;
    assert!(
        (result - expected).abs() < 0.0001,
        "Diagonal signal: expected {}, got {}",
        expected,
        result
    );
}

/// Phiton resonance with negative components.
#[test]
fn test_phiton_resonance_negative_components() {
    let state = phical::qnt::PhiTon::new(-0.3, 0.6);
    let signal = phical::qnt::PhiTon::new(-1.0, 0.5);
    let result = calculate_resonance(&state, &signal);

    let phase = (0.5_f64).atan2(-1.0_f64);
    let cos_p = phase.cos();
    let sin_p = phase.sin();
    let expected = state.phi * cos_p - state.chi * sin_p;
    assert!(
        (result - expected).abs() < 0.0001,
        "Negative components: expected {}, got {}",
        expected,
        result
    );
}

// ─── Task 13.3: FlowField Velocity Classification Tests ─────────────────────
// Validates: Requirement 11.3

/// Exact boundary value: velocity = -0.1 should be Stationary (not MovingAway).
/// The threshold is velocity < -0.1 for MovingAway.
#[test]
fn test_flow_field_classify_at_negative_threshold() {
    // At exactly -0.1, it's NOT less than -0.1, so Stationary
    assert_eq!(classify_velocity(-0.1), FlowVectorState::Stationary);
}

/// Just below -0.1 should be MovingAway.
#[test]
fn test_flow_field_classify_just_below_negative_threshold() {
    assert_eq!(classify_velocity(-0.1001), FlowVectorState::MovingAway);
}

/// Just above -0.1 should be Stationary.
#[test]
fn test_flow_field_classify_just_above_negative_threshold() {
    assert_eq!(classify_velocity(-0.0999), FlowVectorState::Stationary);
}

/// Exact boundary value: velocity = 0.1 should be Stationary (not Approaching).
/// The threshold is velocity > 0.1 for Approaching.
#[test]
fn test_flow_field_classify_at_positive_threshold() {
    // At exactly 0.1, it's NOT greater than 0.1, so Stationary
    assert_eq!(classify_velocity(0.1), FlowVectorState::Stationary);
}

/// Just above 0.1 should be Approaching.
#[test]
fn test_flow_field_classify_just_above_positive_threshold() {
    assert_eq!(
        classify_velocity(0.1001),
        FlowVectorState::Approaching(0.1001)
    );
}

/// Just below 0.1 should be Stationary.
#[test]
fn test_flow_field_classify_just_below_positive_threshold() {
    assert_eq!(classify_velocity(0.0999), FlowVectorState::Stationary);
}

/// Exact boundary value: velocity = 0.8 should be Approaching (not Critical).
/// The threshold is velocity > 0.8 for Critical.
#[test]
fn test_flow_field_classify_at_critical_threshold() {
    // At exactly 0.8, it's NOT greater than 0.8, so Approaching(0.8)
    assert_eq!(classify_velocity(0.8), FlowVectorState::Approaching(0.8));
}

/// Just above 0.8 should be Critical.
#[test]
fn test_flow_field_classify_just_above_critical_threshold() {
    assert_eq!(classify_velocity(0.8001), FlowVectorState::Critical);
}

/// Just below 0.8 should be Approaching.
#[test]
fn test_flow_field_classify_just_below_critical_threshold() {
    assert_eq!(
        classify_velocity(0.7999),
        FlowVectorState::Approaching(0.7999)
    );
}

// ─── Task 13.4: KillerHeuristicPlanner Recording and Pruning Tests ──────────
// Validates: Requirement 11.4

/// Recording adds to front of killer_coordinates (most-recent-first).
#[test]
fn test_planner_recording_most_recent_first() {
    let mut planner = KillerHeuristicPlanner::new();
    planner.record_collision(Vec3::new(1.0, 0.0, 0.0), 1.0);
    planner.record_collision(Vec3::new(2.0, 0.0, 0.0), 1.0);
    planner.record_collision(Vec3::new(3.0, 0.0, 0.0), 1.0);

    let coords = planner.killer_coordinates();
    assert_eq!(coords[0], Vec3::new(3.0, 0.0, 0.0)); // Most recent
    assert_eq!(coords[1], Vec3::new(2.0, 0.0, 0.0));
    assert_eq!(coords[2], Vec3::new(1.0, 0.0, 0.0)); // Oldest
}

/// Max 8 entries, oldest dropped when exceeded.
#[test]
fn test_planner_max_8_entries_oldest_dropped() {
    let mut planner = KillerHeuristicPlanner::new();
    for i in 0..10 {
        planner.record_collision(Vec3::new(i as f32, 0.0, 0.0), 1.0);
    }
    let coords = planner.killer_coordinates();
    assert_eq!(coords.len(), 8);
    // Most recent (i=9) should be first
    assert_eq!(coords[0], Vec3::new(9.0, 0.0, 0.0));
    // Oldest surviving (i=2) should be last
    assert_eq!(coords[7], Vec3::new(2.0, 0.0, 0.0));
}

/// Collisions beyond the kill threshold are not recorded.
#[test]
fn test_planner_ignores_distant_collisions() {
    let mut planner = KillerHeuristicPlanner::new();
    // kill_threshold is 1.5 by default; distance 2.0 should be ignored
    planner.record_collision(Vec3::new(5.0, 0.0, 0.0), 2.0);
    assert_eq!(planner.killer_coordinates().len(), 0);
}

/// Candidates whose rays intersect killer zones are excluded from find_safest_corridor.
#[test]
fn test_planner_prunes_candidates_intersecting_killer_zones() {
    let mut planner = KillerHeuristicPlanner::new();
    // Place a killer in the +X direction
    planner.record_collision(Vec3::new(3.0, 0.0, 0.0), 1.0);

    let candidates = vec![
        Vec3::new(1.0, 0.0, 0.0), // Should be pruned (intersects killer zone at (3,0,0))
        Vec3::new(0.0, 0.0, 1.0), // Should survive
    ];
    let target = Vec3::new(1.0, 0.0, 1.0);
    let result = planner.find_safest_corridor(&candidates, target, &[]);
    // The +X candidate should be pruned, leaving only +Z
    assert_eq!(result, Vec3::new(0.0, 0.0, 1.0));
}

/// When all candidates are pruned, the target direction is returned as fallback.
#[test]
fn test_planner_fallback_to_target_when_all_pruned() {
    let mut planner = KillerHeuristicPlanner::new();
    // Place killers in both candidate directions
    planner.record_collision(Vec3::new(3.0, 0.0, 0.0), 1.0);
    planner.record_collision(Vec3::new(0.0, 0.0, 3.0), 1.0);

    let candidates = vec![Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
    let target = Vec3::new(0.0, 1.0, 0.0);
    // Also add an obstacle that blocks everything remaining
    let obstacles = vec![Aabb::new(
        Vec3::new(-10.0, -10.0, -10.0),
        Vec3::new(10.0, 10.0, 10.0),
    )];
    let result = planner.find_safest_corridor(&candidates, target, &obstacles);
    let expected = target.normalize();
    assert!(
        (result - expected).length() < 0.0001,
        "Expected normalized target {:?}, got {:?}",
        expected,
        result
    );
}

// ─── Task 13.5: Full PhiFly Step Cycle Integration Test ─────────────────────
// Validates: Requirement 11.7

/// Integration test: twitch → resonance → flow update → gap detection.
/// Verifies navigation vectors are finite, non-zero, and point toward non-Critical state.
///
/// Since the engine's flow_field is pub(crate), we test the flow update step
/// using a standalone FlowField, and test the full engine cycle using the
/// engine's public API (twitch, resonance, gap detection, tick).
#[test]
fn test_phifly_full_step_cycle() {
    // Build a small PhiFly engine
    let mut engine = PhiFlyEngineBuilder::new()
        .resolution(8, 8)
        .phiton_capacity(16)
        .temporal_decay(0.1)
        .build()
        .expect("Engine should build with valid config");

    // Step 1: Twitch - generate micro-jitter for parallax extraction
    let jitter = engine.twitch();
    assert!(
        jitter.x.is_finite() && jitter.y.is_finite(),
        "Jitter must be finite"
    );

    // Step 2: Resonance - compute resonance for a set of signals using the jitter
    let signals = vec![
        AOCSignal::new(0.0, 1.0),
        AOCSignal::new(0.5, 0.8),
        AOCSignal::new(1.0, 1.2),
        AOCSignal::new(std::f32::consts::PI, 0.5),
    ];
    let resonance_output = engine.dispatch_resonance_cpu(&signals);
    assert_eq!(resonance_output.len(), signals.len());
    for (i, &val) in resonance_output.iter().enumerate() {
        assert!(
            val.is_finite(),
            "Resonance output[{}] must be finite, got {}",
            i,
            val
        );
    }

    // Step 3: Flow update - test using a standalone FlowField (mirrors engine internals)
    let mut flow_field = FlowField::new(8, 8);
    flow_field.update_velocity(0, 0, 0.5); // Approaching
    flow_field.update_velocity(1, 0, 0.9); // Critical
    flow_field.update_velocity(2, 0, -0.3); // MovingAway
    flow_field.update_velocity(3, 0, 0.05); // Stationary
    flow_field.update_velocity(4, 0, 0.3); // Approaching
    flow_field.update_velocity(5, 0, 0.85); // Critical
    flow_field.update_velocity(6, 0, 0.0); // Stationary
    flow_field.update_velocity(7, 0, -0.5); // MovingAway

    // Verify flow field classifications are correct
    assert_eq!(
        flow_field.get(0, 0).unwrap().state,
        FlowVectorState::Approaching(0.5)
    );
    assert_eq!(
        flow_field.get(1, 0).unwrap().state,
        FlowVectorState::Critical
    );
    assert_eq!(
        flow_field.get(2, 0).unwrap().state,
        FlowVectorState::MovingAway
    );
    assert_eq!(
        flow_field.get(3, 0).unwrap().state,
        FlowVectorState::Stationary
    );

    // Step 4: Gap detection - use the engine's reactive_gap_detection
    // The engine's flow field starts all-stationary, so all positions are gaps
    let gaps = engine.reactive_gap_detection();

    // Verify navigation vectors are finite, non-zero length, and point toward non-Critical
    assert!(
        !gaps.is_empty(),
        "Gap detection should find at least one navigable gap"
    );

    // Compute navigation vectors from the center of the field toward each gap
    let center = glam::Vec2::new(
        engine.resolution().0 as f32 / 2.0,
        engine.resolution().1 as f32 / 2.0,
    );

    // Filter gaps that are not at the center (which would produce a zero-length vector)
    let navigation_vectors: Vec<glam::Vec2> = gaps
        .iter()
        .map(|gap| *gap - center)
        .filter(|v| v.length() > f32::EPSILON)
        .collect();

    assert!(
        !navigation_vectors.is_empty(),
        "Should have at least one non-zero navigation vector"
    );

    for nav_vec in &navigation_vectors {
        // Verify finite (no NaN or infinity)
        assert!(
            nav_vec.x.is_finite() && nav_vec.y.is_finite(),
            "Navigation vector must be finite, got {:?}",
            nav_vec
        );

        // Verify non-zero length
        assert!(
            nav_vec.length() > 0.0,
            "Navigation vector must have non-zero length, got {:?}",
            nav_vec
        );
    }

    // Verify that gap positions point toward FlowVectorState that is not Critical
    for gap in &gaps {
        let x = gap.x as usize;
        let y = gap.y as usize;
        if let Some(flow_vec) = engine.flow_field().get(x, y) {
            assert_ne!(
                flow_vec.state,
                FlowVectorState::Critical,
                "Gap at ({}, {}) should not point to Critical state",
                x,
                y
            );
        }
    }

    // Advance the engine tick to verify the full cycle completes without error
    engine.tick();
    assert_eq!(engine.frame_count(), 1);
}

/// Integration test: multiple step cycles produce consistent results.
#[test]
fn test_phifly_multiple_step_cycles() {
    let mut engine = PhiFlyEngineBuilder::new()
        .resolution(4, 4)
        .phiton_capacity(8)
        .temporal_decay(0.2)
        .build()
        .expect("Engine should build");

    for cycle in 0..5 {
        // Twitch
        let jitter = engine.twitch();
        assert!(
            jitter.x.is_finite() && jitter.y.is_finite(),
            "Cycle {}: jitter must be finite",
            cycle
        );

        // Resonance
        let signals = vec![
            AOCSignal::new(cycle as f32 * 0.3, 1.0),
            AOCSignal::new(cycle as f32 * 0.7, 0.5),
        ];
        let output = engine.dispatch_resonance_cpu(&signals);
        for &val in &output {
            assert!(
                val.is_finite(),
                "Cycle {}: resonance output must be finite",
                cycle
            );
        }

        // Flow update - verify standalone flow field update works correctly
        let mut flow_field = FlowField::new(4, 4);
        flow_field.update_velocity(0, 0, 0.5 + cycle as f32 * 0.1);
        let state = flow_field.get(0, 0).unwrap().state;
        assert_ne!(state, FlowVectorState::Stationary);

        // Gap detection - verify navigation vectors from center to gaps
        let gaps = engine.reactive_gap_detection();
        let center = glam::Vec2::new(
            engine.resolution().0 as f32 / 2.0,
            engine.resolution().1 as f32 / 2.0,
        );
        for gap in &gaps {
            assert!(gap.x.is_finite() && gap.y.is_finite());
            let nav_vec = *gap - center;
            // Navigation vectors from center to gap should be finite
            assert!(nav_vec.x.is_finite() && nav_vec.y.is_finite());
        }
        // At least some gaps should produce non-zero navigation vectors
        let non_zero_count = gaps
            .iter()
            .map(|g| *g - center)
            .filter(|v| v.length() > f32::EPSILON)
            .count();
        assert!(
            non_zero_count > 0,
            "Cycle {}: should have non-zero navigation vectors",
            cycle
        );

        // Tick
        engine.tick();
    }

    assert_eq!(engine.frame_count(), 5);
}
