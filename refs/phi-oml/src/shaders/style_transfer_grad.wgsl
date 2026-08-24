// Style Transfer — Style Gram Gradient compute shader
// Computes: grad[c, s] = scale * sum_j((G_out[c,j] - G_style[c,j]) * F[j, s])
// Dispatched: workgroup(16, 16, 1), dispatch(spatial/16, channels/16, 1)

struct GradParams {
    channels: u32,
    spatial: u32,
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<uniform> params: GradParams;
@group(0) @binding(1) var<storage, read> features: array<f32>;     // [C, spatial]
@group(0) @binding(2) var<storage, read> out_gram: array<f32>;     // [C, C]
@group(0) @binding(3) var<storage, read> style_gram: array<f32>;   // [C, C]
@group(0) @binding(4) var<storage, read_write> grad: array<f32>;   // [C, spatial]

@compute @workgroup_size(16, 16, 1)
fn style_gram_gradient(@builtin(global_invocation_id) gid: vec3<u32>) {
    let s = gid.x;  // spatial index
    let c = gid.y;  // channel index

    let C = params.channels;
    let S = params.spatial;

    if (s >= S || c >= C) {
        return;
    }

    let scale = 2.0 / (f32(C) * f32(C) * f32(S) * f32(S));

    var g: f32 = 0.0;
    for (var j: u32 = 0u; j < C; j = j + 1u) {
        let gram_diff = out_gram[c * C + j] - style_gram[c * C + j];
        g += gram_diff * features[j * S + s];
    }

    grad[c * S + s] = scale * g;
}
