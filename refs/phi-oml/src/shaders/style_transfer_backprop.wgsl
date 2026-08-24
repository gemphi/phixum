// Style Transfer — Backprop through Conv3x3 (transposed convolution)
// Computes input_grad from output_grad through the conv layer weights.
// Also applies ReLU mask (zero grad where feature <= 0).
// Dispatched: workgroup(16, 16, 1), dispatch(W/16, H/16, in_channels)

struct BackpropParams {
    in_channels: u32,
    out_channels: u32,
    height: u32,
    width: u32,
};

@group(0) @binding(0) var<uniform> params: BackpropParams;
@group(0) @binding(1) var<storage, read> feat_grad: array<f32>;       // [out_ch, H, W] gradient from loss
@group(0) @binding(2) var<storage, read> features: array<f32>;        // [out_ch, H, W] forward activations (for ReLU mask)
@group(0) @binding(3) var<storage, read> weights: array<f32>;         // [out_ch, in_ch, 3, 3]
@group(0) @binding(4) var<storage, read_write> input_grad: array<f32>; // [in_ch, H, W]

@compute @workgroup_size(16, 16, 1)
fn backprop_conv(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let ic = gid.z;

    let W = params.width;
    let H = params.height;
    let in_ch = params.in_channels;
    let out_ch = params.out_channels;

    if (x >= W || y >= H || ic >= in_ch) {
        return;
    }

    let spatial = H * W;
    var sum: f32 = 0.0;

    for (var oc: u32 = 0u; oc < out_ch; oc = oc + 1u) {
        // For each output channel, check which kernel positions map to (ic, y, x)
        for (var ky: u32 = 0u; ky < 3u; ky = ky + 1u) {
            for (var kx: u32 = 0u; kx < 3u; kx = kx + 1u) {
                // In forward: out[oc, oy, ox] += in[ic, oy+ky-1, ox+kx-1] * w[oc, ic, ky, kx]
                // In backward: in_grad[ic, y, x] += out_grad[oc, y-ky+1, x-kx+1] * w[oc, ic, ky, kx]
                let oy = i32(y) - i32(ky) + 1;
                let ox = i32(x) - i32(kx) + 1;

                if (oy >= 0 && oy < i32(H) && ox >= 0 && ox < i32(W)) {
                    let out_idx = oc * spatial + u32(oy) * W + u32(ox);
                    // Apply ReLU mask: zero grad where activation was <= 0
                    let activation = features[out_idx];
                    if (activation > 0.0) {
                        let g = feat_grad[out_idx];
                        let w_idx = (oc * in_ch + ic) * 9u + ky * 3u + kx;
                        sum += g * weights[w_idx];
                    }
                }
            }
        }
    }

    input_grad[ic * spatial + y * W + x] = sum;
}
