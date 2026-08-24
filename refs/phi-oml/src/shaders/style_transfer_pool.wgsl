// Style Transfer — Average Pool 2x2 compute shader
// Dispatched per output pixel: workgroup(16, 16, 1), dispatch(oW/16, oH/16, channels)

struct PoolParams {
    channels: u32,
    in_height: u32,
    in_width: u32,
    out_height: u32,
    out_width: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
};

@group(0) @binding(0) var<uniform> params: PoolParams;
@group(0) @binding(1) var<storage, read> input: array<f32>;        // [C, inH, inW]
@group(0) @binding(2) var<storage, read_write> output: array<f32>; // [C, outH, outW]

@compute @workgroup_size(16, 16, 1)
fn avg_pool2x2(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let c = gid.z;

    let oW = params.out_width;
    let oH = params.out_height;
    let iW = params.in_width;
    let iH = params.in_height;
    let ch = params.channels;

    if (x >= oW || y >= oH || c >= ch) {
        return;
    }

    let in_spatial = iH * iW;
    let out_spatial = oH * oW;

    let iy = y * 2u;
    let ix = x * 2u;

    var sum: f32 = 0.0;
    sum += input[c * in_spatial + iy * iW + ix];
    sum += input[c * in_spatial + iy * iW + min(ix + 1u, iW - 1u)];
    sum += input[c * in_spatial + min(iy + 1u, iH - 1u) * iW + ix];
    sum += input[c * in_spatial + min(iy + 1u, iH - 1u) * iW + min(ix + 1u, iW - 1u)];

    output[c * out_spatial + y * oW + x] = sum * 0.25;
}
