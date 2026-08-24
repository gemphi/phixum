# phi-ml

Platform-agnostic ML/spatial-computing framework featuring the **PhiFly active-vision resonance engine**, **Venus symbolic spatial planner**, and **Quantum Semantic Engine**.

This crate replaces all Apple-proprietary dependencies (CoreML, MLCompute, Metal) with portable Rust equivalents (wgpu/WGSL, ONNX Runtime, pure-Rust training primitives).

## PhiFly Active-Vision Paradigm

PhiFly implements an **O(N) resonance model** that replaces traditional O(N²) transformer attention. Instead of computing pairwise attention scores between all tokens, PhiFly encodes information as phase-amplitude signals (AOCSignals) and computes interference patterns via complex multiplication with micro-jitter vectors.

The key insight: where a transformer computes `N × N × 131` floating-point operations for attention, PhiFly computes `N × 12` operations — a linear scan through phase-encoded signals. For inputs exceeding 64 tokens, PhiFly is strictly cheaper than transformer attention.

The active-vision cycle works as follows:
1. **Twitch** — generate micro-jitter for parallax extraction
2. **Resonance** — compute phase interference across all signals (O(N))
3. **Flow field update** — classify motion vectors into collision-risk states
4. **Gap detection** — identify navigable regions in the flow field
5. **Saccade** — orient toward detected gaps

## Venus Symbolic Planner

Venus provides a symbolic spatial planner using **killer-heuristic path pruning** inspired by chess engines. Rather than evaluating all possible navigation directions, Venus remembers recent collision coordinates and instantly prunes any candidate direction whose ray intersects a recorded "killer zone."

Key properties:
- **Liskov-compliant entities** — static obstacles, dynamic agents, and navigable paths all implement the same `VenusSpatialEntity` trait
- **Two-phase corridor search** — fast killer-coordinate cutoff followed by standard collision sweep
- **Bounded memory** — stores at most 8 killer coordinates in most-recent-first order

## How They Replace Transformer Attention

| Aspect | Transformer | PhiFly + Venus |
|--------|------------|----------------|
| Complexity | O(N²) pairwise attention | O(N) resonance scan |
| Spatial reasoning | Learned position embeddings | Explicit flow field + planner |
| Path planning | Implicit in attention weights | Explicit killer-heuristic pruning |
| Feedback loop | None (feedforward) | Architect Loop (Venus↔PhiFly) |

The **Architect Loop** bridges both systems: Venus monitors entity tracking confidence and writes foveal offset adjustments back to PhiFly when a high-confidence dynamic agent is detected (confidence > 0.5).

## Quick Start

```rust
use phi_ml::prelude::*;
use phi_ml::phifly::{PhiFlyEngineBuilder, ActiveVision, AOCSignal};

fn main() {
    // Build a PhiFly engine with default configuration (256×256, CPU, 64 phitons)
    let mut engine = PhiFlyEngineBuilder::new()
        .resolution(128, 128)
        .phiton_capacity(32)
        .temporal_decay(0.1)
        .build()
        .expect("Failed to build PhiFly engine");

    // Generate micro-jitter for parallax extraction
    let jitter = engine.twitch();
    println!("Jitter: ({:.4}, {:.4})", jitter.x, jitter.y);

    // Compute resonance for a batch of signals
    let signals = vec![
        AOCSignal::new(0.0, 1.0),
        AOCSignal::new(std::f32::consts::FRAC_PI_4, 0.8),
        AOCSignal::new(std::f32::consts::PI, 0.5),
    ];
    let phases = engine.dispatch_resonance_cpu(&signals);
    println!("Resonance phases: {:?}", phases);

    // Advance the engine and detect navigable gaps
    engine.tick();
    let gaps = engine.reactive_gap_detection();
    println!("Detected {} navigable gaps", gaps.len());
}
```

## Feature Flags

| Feature | Default | Description |
|---------|---------|-------------|
| `gpu` | ✓ | wgpu-based GPU compute backend for resonance kernel dispatch |
| `quantum` | ✓ | Quantum Semantic Engine for superposition search |
| `training` | | Portable training graph with autograd and optimizers |
| `onnx` | | ONNX model loading and inference |

## License

MIT OR Apache-2.0
