//! wgpu pipeline setup for the resonance compute kernel.
//!
//! Handles adapter/device request, shader module creation, bind group layout,
//! and compute pipeline construction.

use crate::error::PhiMlError;

/// The WGSL shader source for the resonance kernel.
const RESONANCE_SHADER: &str = include_str!("../../shaders/resonance.wgsl");

/// Request a wgpu adapter and device asynchronously.
///
/// Returns `Err(PhiMlError::Compute)` if no compatible GPU adapter or device
/// can be acquired, allowing the caller to fall back to CPU computation.
pub async fn request_device() -> Result<(wgpu::Device, wgpu::Queue), PhiMlError> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });

    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .ok_or_else(|| PhiMlError::Compute {
            operation: "request_adapter".to_string(),
            message: "Failed to acquire a compatible GPU adapter. \
                      No Vulkan, Metal, DX12, or WebGPU backend available."
                .to_string(),
        })?;

    let (device, queue) = adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("phi-ml resonance compute device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
            },
            None,
        )
        .await
        .map_err(|e| PhiMlError::Compute {
            operation: "request_device".to_string(),
            message: format!("Failed to acquire GPU device: {}", e),
        })?;

    Ok((device, queue))
}

/// Create the compute pipeline and bind group layout for the resonance kernel.
///
/// The bind group layout defines three bindings:
/// - Binding 0: Input buffer (read-only storage) — array of AOCSignal (phase, amplitude)
/// - Binding 1: Output buffer (read-write storage) — array of f32 phases
/// - Binding 2: Jitter uniform — struct { x: f32, y: f32 }
pub fn create_pipeline(
    device: &wgpu::Device,
) -> Result<(wgpu::ComputePipeline, wgpu::BindGroupLayout), PhiMlError> {
    // Create shader module from WGSL source
    let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("resonance compute shader"),
        source: wgpu::ShaderSource::Wgsl(RESONANCE_SHADER.into()),
    });

    // Define bind group layout
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("resonance bind group layout"),
        entries: &[
            // Binding 0: Input signals buffer (read-only storage)
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // Binding 1: Output phases buffer (read-write storage)
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // Binding 2: Jitter uniform
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    // Create pipeline layout
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("resonance pipeline layout"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });

    // Create compute pipeline
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("resonance compute pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader_module,
        entry_point: "main",
    });

    Ok((pipeline, bind_group_layout))
}
