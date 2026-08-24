//! Criterion benchmark for GPU resonance kernel throughput.
//!
//! **Validates: Requirements 10.4**
//!
//! Benchmarks the GPU resonance kernel on a 1M+ cell grid and reports cells/second.
//! Since GPU may not be available in CI, this benchmark is conditional — it gracefully
//! skips if no GPU device can be acquired.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use glam::Vec2;

use phi_ml::phifly::aoc::AOCSignal;
use phi_ml::phifly::resonance::cpu_resonance_batch;

/// Generate a large batch of AOCSignals for GPU throughput testing.
fn generate_signals(n: usize) -> Vec<AOCSignal> {
    (0..n)
        .map(|i| {
            let phase = (i as f32 * 0.037) % std::f32::consts::TAU;
            let amplitude = 0.1 + (i as f32 * 0.0001) % 1.5;
            AOCSignal::new(phase, amplitude)
        })
        .collect()
}

/// Attempt to create a GPU compute backend.
/// Returns None if GPU is unavailable (e.g., in CI environments).
#[cfg(feature = "gpu")]
fn try_create_gpu_backend() -> Option<phi_ml::compute::ComputeBackend> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    rt.block_on(phi_ml::compute::ComputeBackend::new()).ok()
}

fn bench_gpu_throughput(c: &mut Criterion) {
    // Grid sizes: 1M+ cells
    let grid_sizes: &[usize] = &[1_048_576, 2_097_152, 4_194_304];
    let jitter = Vec2::new(0.42, 0.73);

    let mut group = c.benchmark_group("gpu_throughput");
    group.sample_size(10); // Fewer samples for large GPU dispatches

    // --- GPU benchmarks (conditional) ---
    #[cfg(feature = "gpu")]
    {
        if let Some(backend) = try_create_gpu_backend() {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("Failed to create tokio runtime");

            for &size in grid_sizes {
                let signals = generate_signals(size);

                group.bench_with_input(BenchmarkId::new("gpu_resonance", size), &size, |b, _| {
                    b.iter(|| {
                        let result = rt.block_on(
                            backend.dispatch_resonance(black_box(&signals), black_box(jitter)),
                        );
                        let _ = black_box(result);
                    });
                });
            }

            // Report throughput metric
            group.throughput(criterion::Throughput::Elements(
                *grid_sizes.last().unwrap() as u64
            ));
        } else {
            eprintln!(
                "GPU not available — skipping GPU throughput benchmarks. \
                 Running CPU fallback benchmarks instead."
            );
        }
    }

    #[cfg(not(feature = "gpu"))]
    {
        eprintln!(
            "GPU feature not enabled — skipping GPU throughput benchmarks. \
             Running CPU fallback benchmarks instead."
        );
    }

    // --- CPU fallback benchmarks (always run for comparison) ---
    for &size in grid_sizes {
        let signals = generate_signals(size);

        group.bench_with_input(
            BenchmarkId::new("cpu_resonance_fallback", size),
            &size,
            |b, _| {
                b.iter(|| {
                    let result = cpu_resonance_batch(black_box(&signals), black_box(jitter));
                    black_box(result);
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_gpu_throughput);
criterion_main!(benches);
