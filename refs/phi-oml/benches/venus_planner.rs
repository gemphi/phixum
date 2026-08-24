//! Criterion benchmark for Venus KillerHeuristicPlanner: pruned vs unpruned path search.
//!
//! **Validates: Requirements 10.5**
//!
//! Benchmarks path search on a 10K+ node graph, comparing the planner with
//! killer coordinates (pruned search) vs without (unpruned full obstacle scan).

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use glam::Vec3;

use phi_ml::venus::{Aabb, KillerHeuristicPlanner};

/// Generate random obstacles distributed in a 3D space.
///
/// Creates `count` axis-aligned bounding boxes with random positions and sizes.
fn generate_obstacles(count: usize, seed: u64) -> Vec<Aabb> {
    let mut obstacles = Vec::with_capacity(count);
    let mut state = seed;

    for _ in 0..count {
        // Simple LCG pseudo-random for deterministic benchmarks
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = ((state >> 33) as f32 / (u32::MAX as f32)) * 200.0 - 100.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let y = ((state >> 33) as f32 / (u32::MAX as f32)) * 200.0 - 100.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let z = ((state >> 33) as f32 / (u32::MAX as f32)) * 200.0 - 100.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let half_size = 0.5 + ((state >> 33) as f32 / (u32::MAX as f32)) * 2.0;

        let center = Vec3::new(x, y, z);
        let half = Vec3::splat(half_size);
        obstacles.push(Aabb::new(center - half, center + half));
    }

    obstacles
}

/// Generate candidate directions distributed on a sphere.
fn generate_candidates(count: usize, seed: u64) -> Vec<Vec3> {
    let mut candidates = Vec::with_capacity(count);
    let mut state = seed;

    for _ in 0..count {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = ((state >> 33) as f32 / (u32::MAX as f32)) * 2.0 - 1.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let y = ((state >> 33) as f32 / (u32::MAX as f32)) * 2.0 - 1.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let z = ((state >> 33) as f32 / (u32::MAX as f32)) * 2.0 - 1.0;

        let dir = Vec3::new(x, y, z);
        if dir.length_squared() > 0.01 {
            candidates.push(dir.normalize());
        }
    }

    candidates
}

/// Create a planner with killer coordinates pre-populated.
fn create_planner_with_killers(killer_count: usize, seed: u64) -> KillerHeuristicPlanner {
    let mut planner = KillerHeuristicPlanner::new();
    let mut state = seed;

    for _ in 0..killer_count {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = ((state >> 33) as f32 / (u32::MAX as f32)) * 20.0 - 10.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let y = ((state >> 33) as f32 / (u32::MAX as f32)) * 20.0 - 10.0;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let z = ((state >> 33) as f32 / (u32::MAX as f32)) * 20.0 - 10.0;

        // Record with distance below threshold to ensure it's stored
        planner.record_collision(Vec3::new(x, y, z), 0.5);
    }

    planner
}

fn bench_venus_planner(c: &mut Criterion) {
    // 10K+ obstacles for the graph
    let obstacle_counts: &[usize] = &[10_000, 25_000, 50_000];
    let candidate_count = 256;
    let target = Vec3::new(50.0, 0.0, 50.0);

    let mut group = c.benchmark_group("venus_planner");
    group.sample_size(50);

    for &obs_count in obstacle_counts {
        let obstacles = generate_obstacles(obs_count, 42);
        let candidates = generate_candidates(candidate_count, 123);

        // --- Unpruned: planner with NO killer coordinates ---
        let planner_no_killers = KillerHeuristicPlanner::new();

        group.bench_with_input(
            BenchmarkId::new("unpruned_search", obs_count),
            &obs_count,
            |b, _| {
                b.iter(|| {
                    let result = planner_no_killers.find_safest_corridor(
                        black_box(&candidates),
                        black_box(target),
                        black_box(&obstacles),
                    );
                    black_box(result);
                });
            },
        );

        // --- Pruned: planner WITH killer coordinates ---
        // Use 8 killer coordinates (the default max)
        let planner_with_killers = create_planner_with_killers(8, 999);

        group.bench_with_input(
            BenchmarkId::new("pruned_search", obs_count),
            &obs_count,
            |b, _| {
                b.iter(|| {
                    let result = planner_with_killers.find_safest_corridor(
                        black_box(&candidates),
                        black_box(target),
                        black_box(&obstacles),
                    );
                    black_box(result);
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_venus_planner);
criterion_main!(benches);
