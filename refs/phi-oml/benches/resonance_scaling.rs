//! Criterion benchmarks comparing PhiFly O(N) resonance vs Transformer O(N²).
//!
//! **Validates: Requirements 10.1, 10.2, 10.3, 10.6**
//!
//! Benchmarks actual `cpu_resonance_batch` execution for PhiFly and a simulated
//! O(N²) loop for the Transformer model across input sizes: 64, 256, 1024, 4096, 16384.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use glam::Vec2;

use phi_ml::phifly::aoc::AOCSignal;
use phi_ml::phifly::resonance::{cpu_resonance_batch, PhiFlyResonanceModel, TransformerModel};

/// Generate a batch of AOCSignals with varying phase and amplitude.
fn generate_signals(n: usize) -> Vec<AOCSignal> {
    (0..n)
        .map(|i| {
            let phase = (i as f32 * 0.1) % std::f32::consts::TAU;
            let amplitude = 0.5 + (i as f32 * 0.01) % 1.0;
            AOCSignal::new(phase, amplitude)
        })
        .collect()
}

/// Simulated Transformer O(N²) attention computation.
///
/// Performs N×N iterations with a lightweight floating-point operation
/// to model the quadratic scaling of self-attention.
fn simulated_transformer_attention(n: usize) -> f32 {
    let mut acc: f32 = 0.0;
    for i in 0..n {
        for j in 0..n {
            // Simulate dot-product attention: lightweight FP work per pair
            let q = (i as f32 * 0.01).sin();
            let k = (j as f32 * 0.01).cos();
            acc += q * k;
        }
    }
    acc
}

fn bench_resonance_scaling(c: &mut Criterion) {
    let sizes: &[usize] = &[64, 256, 1024, 4096, 16384];
    let jitter = Vec2::new(0.5, 0.3);

    let mut group = c.benchmark_group("resonance_scaling");
    group.sample_size(100);

    for &size in sizes {
        let signals = generate_signals(size);

        // Benchmark PhiFly O(N) resonance
        group.bench_with_input(BenchmarkId::new("phifly_resonance", size), &size, |b, _| {
            b.iter(|| {
                let result = cpu_resonance_batch(black_box(&signals), black_box(jitter));
                black_box(result);
            });
        });

        // Benchmark simulated Transformer O(N²) attention
        group.bench_with_input(
            BenchmarkId::new("transformer_attention", size),
            &size,
            |b, &n| {
                b.iter(|| {
                    let result = simulated_transformer_attention(black_box(n));
                    black_box(result);
                });
            },
        );
    }

    group.finish();

    // Also benchmark the flop-count models to verify they are consistent
    let mut model_group = c.benchmark_group("flop_count_models");
    model_group.sample_size(100);

    for &size in sizes {
        model_group.bench_with_input(BenchmarkId::new("phifly_flops", size), &size, |b, &n| {
            b.iter(|| {
                black_box(PhiFlyResonanceModel::flop_count(black_box(n)));
            });
        });

        model_group.bench_with_input(
            BenchmarkId::new("transformer_flops", size),
            &size,
            |b, &n| {
                b.iter(|| {
                    black_box(TransformerModel::flop_count(black_box(n)));
                });
            },
        );
    }

    model_group.finish();
}

criterion_group!(benches, bench_resonance_scaling);
criterion_main!(benches);
