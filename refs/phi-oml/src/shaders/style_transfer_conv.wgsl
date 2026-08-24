// Style Transfer — Conv3x3 + ReLU compute shader
// Dispatched per output pixel: workgroup(16, 16, 1), dispatch(W/16, H/16, out_channels)
//
// Layout: planar format [C, H, W] stored as flat f32 buffers.

struct ConvParams {
    in_channels: u32,
    out_channels: u32,
    height: u32,
    width: u32,
};

@group(0) @binding(0) var<uniform> params: ConvParams;
@group(0) @binding(1) var<storage, read> input: array<f32>;       // [in_ch, H, W]
@group(0) @binding(2) var<storage, read> weights: array<f32>;     // [out_ch, in_ch, 3, 3]
@group(0) @binding(3) var<storage, read_write> output: array<f32>; // [out_ch, H, W]

@compute @workgroup_size(16, 16, 1)
fn conv3x3_relu(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let oc = gid.z;

    let W = params.width;
    let H = params.height;
    let in_ch = params.in_channels;
    let out_ch = params.out_channels;

    if (x >= W || y >= H || oc >= out_ch) {
        return;
    }

    var sum: f32 = 0.0;
    let spatial = H * W;

    for (var ic: u32 = 0u; ic < in_ch; ic = ic + 1u) {
        let weight_base = (oc * in_ch + ic) * 9u;
        for (var ky: u32 = 0u; ky < 3u; ky = ky + 1u) {
            for (var kx: u32 = 0u; kx < 3u; kx = kx + 1u) {
                let sy = clamp(i32(y) + i32(ky) - 1, 0, i32(H) - 1);
                let sx = clamp(i32(x) + i32(kx) - 1, 0, i32(W) - 1);
                let in_idx = ic * spatial + u32(sy) * W + u32(sx);
                let w_idx = weight_base + ky * 3u + kx;
                sum = sum + input[in_idx] * weights[w_idx];
            }
        }
    }

    // ReLU
    let out_idx = oc * spatial + y * W + x;
    output[out_idx] = max(sum, 0.0);
}
