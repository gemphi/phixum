//! Basic resonance computation example.
//!
//! Demonstrates creating a PhiFlyEngine, generating micro-jitter via twitch,
//! and computing resonance phases for a batch of AOC signals.

use phi_ml::phifly::{AOCSignal, ActiveVision, PhiFlyEngineBuilder};

fn main() {
    // Build a PhiFly engine with custom configuration
    let mut engine = PhiFlyEngineBuilder::new()
        .resolution(128, 128)
        .phiton_capacity(32)
        .temporal_decay(0.1)
        .build()
        .expect("Failed to build PhiFly engine");

    println!("PhiFly Engine created:");
    println!("  Resolution: {:?}", engine.resolution());
    println!("  Frame count: {}", engine.frame_count());

    // Generate micro-jitter for parallax extraction
    let jitter = engine.twitch();
    println!("\nMicro-jitter: ({:.6}, {:.6})", jitter.x, jitter.y);

    // Create a batch of AOC signals with varying phases and amplitudes
    let signals = vec![
        AOCSignal::new(0.0, 1.0),
        AOCSignal::new(std::f32::consts::FRAC_PI_4, 0.8),
        AOCSignal::new(std::f32::consts::FRAC_PI_2, 0.6),
        AOCSignal::new(std::f32::consts::PI, 0.5),
        AOCSignal::new(-std::f32::consts::FRAC_PI_4, 0.9),
    ];

    // Compute resonance on the CPU path
    let phases = engine.dispatch_resonance_cpu(&signals);
    println!("\nResonance phases for {} signals:", signals.len());
    for (i, (signal, phase)) in signals.iter().zip(phases.iter()).enumerate() {
        println!(
            "  Signal {}: phase={:.4} amp={:.4} → resonance={:.6}",
            i, signal.phase, signal.amplitude, phase
        );
    }

    // Demonstrate signal interference
    let sig_a = AOCSignal::new(0.0, 1.0);
    let sig_b = AOCSignal::new(std::f32::consts::FRAC_PI_2, 1.0);
    let result = sig_a.interfere(&sig_b);
    println!("\nSignal interference:");
    println!("  A: phase={:.4}, amp={:.4}", sig_a.phase, sig_a.amplitude);
    println!("  B: phase={:.4}, amp={:.4}", sig_b.phase, sig_b.amplitude);
    println!(
        "  Result: phase={:.4}, amp={:.4}",
        result.phase, result.amplitude
    );

    // Advance the engine and detect gaps
    engine.tick();
    let gaps = engine.reactive_gap_detection();
    println!("\nAfter tick:");
    println!("  Frame count: {}", engine.frame_count());
    println!("  Navigable gaps detected: {}", gaps.len());
}
