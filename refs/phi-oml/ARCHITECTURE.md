# Architecture

## Module Structure

```
phi-oml/
├── src/
│   ├── lib.rs              — Crate root, feature gates, public re-exports
│   ├── prelude.rs          — Re-exports of primary types
│   ├── error.rs            — Unified PhiMlError enum (thiserror)
│   ├── phifly/             — PhiFly active-vision resonance engine
│   │   ├── mod.rs          — PhiFlyEngine struct and builder
│   │   ├── aoc.rs          — AOCSignal: phase+amplitude with interference
│   │   ├── phiton.rs       — Phiton resonance via phical::qnt::PhiTon
│   │   ├── gemgum.rs       — Temporal decay adhesion and foveal weighting
│   │   ├── flow_field.rs   — FlowField grid, velocity classification, color mapping
│   │   ├── active_vision.rs— ActiveVision trait (twitch, saccade)
│   │   └── resonance.rs    — CPU resonance computation, O(N) complexity model
│   ├── veenux/              — Vnux symbolic spatial planner
│   │   ├── mod.rs          — Vnux Engine struct and builder
│   │   ├── entity.rs       — Vnux SpatialEntity trait + concrete types
│   │   ├── planner.rs      — KillerHeuristicPlanner
│   │   └── corridor.rs     — Corridor search with ray-AABB intersection
│   ├── architect.rs        — Architect Loop (Veenux ↔ PhiFly feedback)
│   ├── serialization/      — Versioned binary and JSON formats
│   │   ├── mod.rs          — Public serialization API
│   │   ├── binary.rs       — PHML binary format with CRC32 (POML)
│   │   └── json.rs         — JSON serialization via serde_json
│   ├── compute/            — [Feature: gpu] wgpu compute backend
│   │   ├── mod.rs          — ComputeBackend struct
│   │   ├── pipeline.rs     — wgpu pipeline setup
│   │   └── dispatch.rs     — Kernel dispatch logic
│   ├── training/           — [Feature: training] Portable training graph
│   │   ├── mod.rs          — Training module root
│   │   ├── tensor.rs       — Differentiable Tensor type
│   │   ├── autograd.rs     — Reverse-mode automatic differentiation
│   │   ├── layer.rs        — Layer abstractions (FC, Conv, Norm, etc.)
│   │   ├── optimizer.rs    — SGD, Adam, AdamW
│   │   ├── phifly_trainer.rs — PhiFly-specific training nodes
│   │   └── gpu_dispatch.rs — GPU dispatch for tensor ops
│   └── quantum/            — [Feature: quantum] Quantum Semantic Engine
│       ├── mod.rs          — QuantumSemanticEngine struct
│       └── search.rs       — Superposition search
├── shaders/
│   └── resonance.wgsl      — Portable WGSL resonance kernel
├── examples/
│   ├── basic_resonance.rs  — PhiFly engine creation and resonance computation
│   ├── flow_field_viz.rs   — Flow field creation and velocity updates
│   ├── veenux_planning.rs   — Veenux path planning with obstacles
│   └── model_training.rs   — Training graph forward pass
└── Cargo.toml
```

## Top-Level Modules

| Module | Feature Gate | Purpose |
|--------|-------------|---------|
| `phifly` | always | O(N) active-vision resonance engine |
| `veenux` | always | Symbolic spatial planner with killer-heuristic pruning |
| `architect` | always | Veenux ↔PhiFly feedback loop |
| `serialization` | always | Binary (PHML) and JSON state persistence |
| `error` | always | Unified error types |
| `prelude` | always | Convenience re-exports |
| `compute` | `gpu` | wgpu-based GPU compute backend |
| `training` | `training` | Differentiable tensors, layers, optimizers |
| `quantum` | `quantum` | Quantum superposition search |

## Data Flow

```
Sensor Input
    │
    ▼
┌─────────────────────────────────────────────────┐
│  PhiFly Engine                                  │
│                                                 │
│  1. twitch() → micro-jitter vector             │
│  2. AOCSignals → complex multiplication        │
│     with jitter (resonance kernel)             │
│  3. Resonance output → FlowField update        │
│  4. FlowField → velocity classification        │
│  5. reactive_gap_detection() → nav candidates  │
│                                                 │
└────────────────────┬────────────────────────────┘
                     │ Navigation candidates
                     ▼
┌─────────────────────────────────────────────────┐
│  Architect Loop                                 │
│                                                 │
│  • Receives nav candidates from PhiFly         │
│  • Queries Veenux for entity tracking           │
│  • If highest-confidence agent > 0.5:          │
│    writes foveal offset back to PhiFly         │
│                                                 │
└────────────────────┬────────────────────────────┘
                     │ Entity tracking + confidence
                     ▼
┌─────────────────────────────────────────────────┐
│  Veenux Engine                                   │
│                                                 │
│  • Maintains Veenux SpatialEntity collection     │
│  • KillerHeuristicPlanner:                     │
│    Phase 1: killer-coordinate fast cutoff      │
│    Phase 2: standard collision sweep           │
│  • Returns safest corridor direction           │
│                                                 │
└─────────────────────────────────────────────────┘
```

## Architect's Loop Feedback Mechanism

**Entry point:** `ArchitectLoop::feedback(entities, phifly)`

The Architect Loop is the bidirectional bridge between Veenux (symbolic planning) and PhiFly (active vision). It runs as follows:

1. **Entity scan** — The loop iterates over all Veenux entities, filtering for `DynamicAgent` types.

2. **Confidence evaluation** — It selects the dynamic agent with the highest `tracking_confidence()` value.

3. **Threshold check** — If the best agent's confidence exceeds 0.5, the loop proceeds to adjust PhiFly's foveal focus.

4. **Foveal offset computation** — The direction from the origin toward the tracked entity is projected onto the 2D plane and normalized. This becomes the foveal offset.

5. **PhiFly adjustment** — The computed offset is written to PhiFly's jitter field (scaled by 0.1), directing the engine's active-vision attention toward the tracked entity.

6. **Cycle repeats** — On the next tick, PhiFly's resonance computation incorporates the new jitter, producing updated flow field states that feed back into Veenux entity tracking.

This creates a closed-loop system where symbolic entity awareness (Veenux ) continuously steers low-level perceptual attention (PhiFly), and perceptual updates refine symbolic tracking confidence.
