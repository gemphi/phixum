# Vision Task Models

High-level, turnkey vision ML models with both CPU and GPU execution paths.

## Modules

| File | Description |
|------|-------------|
| `style_transfer.rs` | CPU neural style transfer — Gram matrix optimization with 3-layer Gabor filter bank |
| `gpu_style_transfer.rs` | GPU-accelerated style transfer via wgpu compute shaders (512×512, 64 styles) |
| `image_classifier.rs` | Image classification with transfer learning from feature extractor backbones |
| `object_detector.rs` | Object detection with bounding boxes, confidence filtering, and NMS |

## Style Transfer Architecture

The style transfer uses a deterministic 3-layer convolutional feature extractor:

```
Layer 0:  3 → 16 channels  (full resolution)
Layer 1: 16 → 32 channels  (half resolution after 2×2 avg pool)
Layer 2: 32 → 64 channels  (quarter resolution after 2×2 avg pool)
```

Optimization minimizes:
- **Style loss**: Gram matrix difference at all 3 layers (weighted 1:2:4)
- **Content loss**: Feature difference at layer 1

### CPU Path (`MLStyleTransfer`)

Pure Rust, no dependencies beyond `std`. Works at any resolution but practical at ≤128×128.

### GPU Path (`GpuStyleTransfer`)

Requires `gpu` feature flag. Dispatches all operations as wgpu compute shaders:
- Filter weights uploaded once, reused across all 64 styles
- Full optimization loop runs on-device (no CPU roundtrip per iteration for core ops)
- Targets 512×512 resolution at interactive speeds on discrete GPUs

```rust
use phi_oml::vision::task::gpu_style_transfer::{GpuStyleTransfer, GPU_WIDTH, GPU_HEIGHT};

let engine = GpuStyleTransfer::new(config).await?;
let result = engine.transfer(&style_f32, &content_f32).await?;
// Or batch:
let results = engine.transfer_batch(&styles, &content_f32).await?;
```

## Feature Flags

- `vision` — enables vision task module compilation
- `gpu` — enables wgpu compute shader path (pulls in `wgpu`, `bytemuck`)
