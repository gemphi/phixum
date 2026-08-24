// Style Transfer — Format conversion shaders
// HWC interleaved (f32) <-> planar CHW (f32)
// Dispatched: workgroup(16, 16, 1), dispatch(W/16, H/16, 1)

struct ConvertParams {
    height: u32,
    width: u32,
    channels: u32,  // always 3 for RGB
    _pad: u32,
};

@group(0) @binding(0) var<uniform> params: ConvertParams;
@group(0) @binding(1) var<storage, read> input: array<f32>;
@group(0) @binding(2) var<storage, read_write> output: array<f32>;

// HWC -> CHW (planar)
@compute @workgroup_size(16, 16, 1)
fn hwc_to_planar(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;

    let W = params.width;
    let H = params.height;
    let C = params.channels;

    if (x >= W || y >= H) {
        return;
    }

    let pixel_idx = y * W + x;
    let hwc_base = pixel_idx * C;
    let spatial = H * W;

    for (var c: u32 = 0u; c < C; c = c + 1u) {
        output[c * spatial + pixel_idx] = input[hwc_base + c];
    }
}

// CHW (planar) -> HWC
@compute @workgroup_size(16, 16, 1)
fn planar_to_hwc(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;

    let W = params.width;
    let H = params.height;
    let C = params.channels;

    if (x >= W || y >= H) {
        return;
    }

    let pixel_idx = y * W + x;
    let hwc_base = pixel_idx * C;
    let spatial = H * W;

    for (var c: u32 = 0u; c < C; c = c + 1u) {
        output[hwc_base + c] = input[c * spatial + pixel_idx];
    }
}

// Accumulate gradient: dst[i] += weight * src[i]
// Dispatched: workgroup(256, 1, 1), dispatch(ceil(len/256), 1, 1)
struct AccumParams {
    length: u32,
    weight: f32,
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<uniform> accum_params: AccumParams;
@group(0) @binding(1) var<storage, read> src: array<f32>;
@group(0) @binding(2) var<storage, read_write> dst: array<f32>;

@compute @workgroup_size(256, 1, 1)
fn accumulate_gradient(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= accum_params.length) {
        return;
    }
    dst[idx] = dst[idx] + accum_params.weight * src[idx];
}
