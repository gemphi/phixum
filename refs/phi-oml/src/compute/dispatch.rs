//! Batch dispatch logic for the resonance compute kernel.
//!
//! Handles GPU buffer creation, data upload, compute shader dispatch,
//! and result readback. Supports up to 4096×4096 = 16,777,216 cells.

use glam::Vec2;
use wgpu::util::DeviceExt;

use crate::error::PhiMlError;
use crate::phifly::aoc::AOCSignal;

/// Maximum number of cells supported per dispatch (4096 × 4096).
pub const MAX_CELLS: usize = 4096 * 4096;

/// Workgroup size matching the WGSL shader's @workgroup_size(256).
const WORKGROUP_SIZE: u32 = 256;

/// GPU-side representation of an AOCSignal (phase, amplitude) — matches WGSL struct layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct GpuAOCSignal {
    phase: f32,
    amplitude: f32,
}

/// GPU-side representation of the jitter uniform — matches WGSL struct layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct GpuJitter {
    x: f32,
    y: f32,
}

/// Dispatch the resonance kernel on the GPU for a batch of signals.
///
/// # Arguments
/// - `device`: The wgpu device for buffer creation
/// - `queue`: The wgpu queue for command submission
/// - `pipeline`: The compiled compute pipeline
/// - `bind_group_layout`: The bind group layout for buffer bindings
/// - `signals`: Input AOCSignal slice (phase + amplitude per element)
/// - `jitter`: The jitter vector (x, y)
///
/// # Returns
/// A `Vec<f32>` of output phases, one per input signal.
///
/// # Errors
/// Returns `PhiMlError::Compute` if:
/// - The input exceeds MAX_CELLS (16,777,216)
/// - Buffer mapping fails
pub async fn dispatch_resonance(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    bind_group_layout: &wgpu::BindGroupLayout,
    signals: &[AOCSignal],
    jitter: Vec2,
) -> Result<Vec<f32>, PhiMlError> {
    let count = signals.len();

    if count == 0 {
        return Ok(Vec::new());
    }

    if count > MAX_CELLS {
        return Err(PhiMlError::Compute {
            operation: "dispatch_resonance".to_string(),
            message: format!(
                "Input size {} exceeds maximum supported cells ({})",
                count, MAX_CELLS
            ),
        });
    }

    // Convert AOCSignals to GPU-compatible layout
    let gpu_signals: Vec<GpuAOCSignal> = signals
        .iter()
        .map(|s| GpuAOCSignal {
            phase: s.phase,
            amplitude: s.amplitude,
        })
        .collect();

    let gpu_jitter = GpuJitter {
        x: jitter.x,
        y: jitter.y,
    };

    // Create input buffer
    let input_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("resonance input buffer"),
        contents: bytemuck::cast_slice(&gpu_signals),
        usage: wgpu::BufferUsages::STORAGE,
    });

    // Create output buffer (uninitialized, will be written by shader)
    let output_size = (count * std::mem::size_of::<f32>()) as u64;
    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("resonance output buffer"),
        size: output_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    // Create staging buffer for readback
    let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("resonance staging buffer"),
        size: output_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    // Create jitter uniform buffer
    let jitter_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("resonance jitter uniform"),
        contents: bytemuck::bytes_of(&gpu_jitter),
        usage: wgpu::BufferUsages::UNIFORM,
    });

    // Create bind group
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("resonance bind group"),
        layout: bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: jitter_buffer.as_entire_binding(),
            },
        ],
    });

    // Calculate dispatch dimensions
    let num_workgroups = (count as u32).div_ceil(WORKGROUP_SIZE);

    // Encode and submit commands
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("resonance compute encoder"),
    });

    {
        let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("resonance compute pass"),
            timestamp_writes: None,
        });
        compute_pass.set_pipeline(pipeline);
        compute_pass.set_bind_group(0, &bind_group, &[]);
        compute_pass.dispatch_workgroups(num_workgroups, 1, 1);
    }

    // Copy output to staging buffer for CPU readback
    encoder.copy_buffer_to_buffer(&output_buffer, 0, &staging_buffer, 0, output_size);

    queue.submit(std::iter::once(encoder.finish()));

    // Map the staging buffer and read results
    let buffer_slice = staging_buffer.slice(..);
    let (sender, receiver) = tokio::sync::oneshot::channel();

    buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });

    device.poll(wgpu::Maintain::Wait);

    receiver
        .await
        .map_err(|_| PhiMlError::Compute {
            operation: "dispatch_resonance".to_string(),
            message: "Buffer map channel closed unexpectedly".to_string(),
        })?
        .map_err(|e| PhiMlError::Compute {
            operation: "dispatch_resonance".to_string(),
            message: format!("Failed to map output buffer: {:?}", e),
        })?;

    // Read the mapped data
    let data = buffer_slice.get_mapped_range();
    let results: Vec<f32> = bytemuck::cast_slice(&data).to_vec();
    drop(data);
    staging_buffer.unmap();

    Ok(results)
}
