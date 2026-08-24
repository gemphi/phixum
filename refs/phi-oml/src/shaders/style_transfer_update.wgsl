// Style Transfer — Pixel Update (gradient descent step)
// Applies accumulated gradient to output image with clamping.
// Dispatched: workgroup(256, 1, 1), dispatch(ceil(pixels*3/256), 1, 1)

struct UpdateParams {
    num_elements: u32,  // H * W * 3
    learning_rate: f32,
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<uniform> params: UpdateParams;
@group(0) @binding(1) var<storage, read_write> pixels: array<f32>;   // [H*W*3] HWC interleaved
@group(0) @binding(2) var<storage, read> gradient: array<f32>;       // [H*W*3] accumulated gradient

@compute @workgroup_size(256, 1, 1)
fn update_pixels(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= params.num_elements) {
        return;
    }

    let val = pixels[idx] - params.learning_rate * gradient[idx];
    pixels[idx] = clamp(val, 0.0, 1.0);
}
