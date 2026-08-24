// Resonance kernel — portable WGSL compute shader.
//
// Performs O(N) phase interference computation replacing O(N²) transformer attention.
//
// Algorithm per element:
// 1. Read AOCSignal (phase f32, amplitude f32) from input buffer
// 2. Read jitter (f32 x, f32 y) from uniform
// 3. Convert signal to complex: (amplitude * cos(phase), amplitude * sin(phase))
// 4. Complex multiply with jitter: (sig.re*jit.x - sig.im*jit.y, sig.re*jit.y + sig.im*jit.x)
// 5. Output phase: atan2(result.im, result.re)

struct AOCSignal {
    phase: f32,
    amplitude: f32,
}

struct Jitter {
    x: f32,
    y: f32,
}

@group(0) @binding(0) var<storage, read> input_signals: array<AOCSignal>;
@group(0) @binding(1) var<storage, read_write> output_phases: array<f32>;
@group(0) @binding(2) var<uniform> jitter: Jitter;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    let count = arrayLength(&input_signals);

    if idx >= count {
        return;
    }

    let signal = input_signals[idx];

    // Step 1-2: Convert signal to complex representation
    let sig_re = signal.amplitude * cos(signal.phase);
    let sig_im = signal.amplitude * sin(signal.phase);

    // Step 3: Jitter as complex number
    let jit_x = jitter.x;
    let jit_y = jitter.y;

    // Step 4: Complex multiply (sig * jitter)
    let res_re = sig_re * jit_x - sig_im * jit_y;
    let res_im = sig_re * jit_y + sig_im * jit_x;

    // Step 5: Output phase via atan2
    output_phases[idx] = atan2(res_im, res_re);
}
