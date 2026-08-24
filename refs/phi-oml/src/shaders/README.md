# Style Transfer WGSL Compute Shaders

GPU-accelerated neural style transfer pipeline running at 512×512 with 64 styles via wgpu compute dispatches.

## Pipeline Overview

```
Content Image (HWC f32)
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │
│  convert.wgsl        │  hwc_to_planar / planar_to_hwc / accumulate_gradient
└─────────────────────┘
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │  3 layers: 3→16→32→64 channels
│  conv.wgsl           │  conv3x3 + ReLU, workgroup(16,16,1)
└─────────────────────┘
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │  2×2 average pooling between layers
│  pool.wgsl           │  workgroup(16,16,1)
└─────────────────────┘
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │  Gram matrix G[i,j] = (1/S) Σ F[i,s]·F[j,s]
│  gram.wgsl           │  workgroup(8,8,1), upper-triangle + mirror
└─────────────────────┘
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │  dL/dF from Gram difference
│  grad.wgsl           │  workgroup(16,16,1)
└─────────────────────┘
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │  Transposed conv (backprop through layer)
│  backprop.wgsl       │  Applies ReLU mask, workgroup(16,16,1)
└─────────────────────┘
    │
    ▼
┌─────────────────────┐
│  style_transfer_     │  pixel -= lr * gradient, clamp [0,1]
│  update.wgsl         │  workgroup(256,1,1)
└─────────────────────┘
```

## Data Layout

All feature maps use **planar CHW** format: `[channels, height, width]` stored as flat `array<f32>`.

Images at the API boundary use **interleaved HWC** format: `[height * width * 3]` with RGB channels.

## Dispatch Strategy

| Shader | Workgroup Size | Dispatch Dimensions |
|--------|---------------|---------------------|
| conv3x3_relu | (16, 16, 1) | (W/16, H/16, out_channels) |
| avg_pool2x2 | (16, 16, 1) | (outW/16, outH/16, channels) |
| compute_gram | (8, 8, 1) | (C/8, C/8, 1) |
| style_gram_gradient | (16, 16, 1) | (spatial/16, channels/16, 1) |
| backprop_conv | (16, 16, 1) | (W/16, H/16, in_channels) |
| update_pixels | (256, 1, 1) | (ceil(N/256), 1, 1) |
| hwc_to_planar | (16, 16, 1) | (W/16, H/16, 1) |
| planar_to_hwc | (16, 16, 1) | (W/16, H/16, 1) |
| accumulate_gradient | (256, 1, 1) | (ceil(N/256), 1, 1) |

## Feature Gate

All GPU code is behind `#[cfg(feature = "gpu")]`. The `gpu` feature pulls in `wgpu` and `bytemuck`.

```toml
cargo run --example style_transfer_demo --features "vision,gpu" --release
```
