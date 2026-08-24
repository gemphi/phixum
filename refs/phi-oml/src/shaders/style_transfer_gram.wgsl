// Style Transfer — Gram Matrix compute shader
// Computes G[i][j] = (1/spatial) * sum_s(F[i,s] * F[j,s])
// Dispatched: workgroup(8, 8, 1), dispatch(channels/8, channels/8, 1)
// Uses atomics-free approach: each thread computes one (i,j) element.

struct GramParams {
    channels: u32,
    spatial: u32,  // H * W
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<uniform> params: GramParams;
@group(0) @binding(1) var<storage, read> features: array<f32>;     // [C, spatial]
@group(0) @binding(2) var<storage, read_write> gram: array<f32>;   // [C, C] row-major

@compute @workgroup_size(8, 8, 1)
fn compute_gram(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    let j = gid.y;
    let C = params.channels;
    let S = params.spatial;

    if (i >= C || j >= C) {
        return;
    }

    // Only compute upper triangle + diagonal, then mirror
    if (j < i) {
        return;
    }

    var dot: f32 = 0.0;
    let base_i = i * S;
    let base_j = j * S;

    // Process in chunks of 4 for better throughput
    let chunks = S / 4u;
    let remainder = S % 4u;

    for (var k: u32 = 0u; k < chunks; k = k + 1u) {
        let idx = k * 4u;
        dot += features[base_i + idx] * features[base_j + idx];
        dot += features[base_i + idx + 1u] * features[base_j + idx + 1u];
        dot += features[base_i + idx + 2u] * features[base_j + idx + 2u];
        dot += features[base_i + idx + 3u] * features[base_j + idx + 3u];
    }
    for (var k: u32 = chunks * 4u; k < S; k = k + 1u) {
        dot += features[base_i + k] * features[base_j + k];
    }

    let norm = 1.0 / f32(S);
    let val = dot * norm;

    gram[i * C + j] = val;
    if (i != j) {
        gram[j * C + i] = val;
    }
}
