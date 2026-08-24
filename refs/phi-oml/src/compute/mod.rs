//! Portable GPU compute backend using wgpu.
//!
//! Provides a hardware-agnostic compute pipeline for dispatching the resonance
//! kernel on Vulkan, Metal, DX12, and WebGPU backends. Falls back to CPU
//! computation when GPU is unavailable.

pub mod device;
#[cfg(feature = "gpu")]
pub mod dispatch;
#[cfg(feature = "gpu")]
pub mod pipeline;
#[cfg(feature = "gpu")]
pub mod resonance_gpu;
#[cfg(feature = "compute")]
pub mod tensor;

pub use device::{gpu_available, ComputeDevice};
#[cfg(feature = "compute")]
pub use tensor::{DType, Tensor};
#[cfg(feature = "gpu")]
pub use resonance_gpu::ResonanceGpuPipeline;

#[cfg(feature = "gpu")]
use glam::Vec2;

#[allow(unused_imports)]
use crate::error::PhiMlError;
#[cfg(feature = "gpu")]
use crate::phifly::aoc::AOCSignal;
#[cfg(feature = "gpu")]
use crate::phifly::resonance::cpu_resonance_batch;

/// Compute preference for selecting the execution backend.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ComputePreference {
    /// Use CPU-only computation (always available).
    Cpu,
    /// Prefer CPU but allow GPU for large batches.
    CpuAndGpu,
    /// Use all available compute resources (runtime selects optimal).
    #[default]
    All,
}

/// Portable GPU compute backend wrapping a wgpu device and queue.
///
/// When GPU is available, dispatches the resonance kernel as a WGSL compute
/// shader. When GPU is unavailable, returns an error so the caller can
/// fall back to the CPU path.
#[cfg(feature = "gpu")]
pub struct ComputeBackend {
    /// The wgpu device for creating buffers and pipelines.
    device: wgpu::Device,
    /// The wgpu queue for submitting command buffers.
    queue: wgpu::Queue,
    /// The compiled compute pipeline for the resonance kernel.
    pipeline: wgpu::ComputePipeline,
    /// Bind group layout for input/output/uniform buffers.
    bind_group_layout: wgpu::BindGroupLayout,
}

#[cfg(feature = "gpu")]
impl std::fmt::Debug for ComputeBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ComputeBackend")
            .field("gpu_available", &true)
            .finish()
    }
}

#[cfg(feature = "gpu")]
impl ComputeBackend {
    /// Attempt to create a new ComputeBackend by requesting a GPU adapter and device.
    ///
    /// Returns `Err(PhiMlError::Compute)` if wgpu fails to acquire a compatible
    /// GPU device, allowing the caller to fall back to CPU computation.
    pub async fn new() -> Result<Self, PhiMlError> {
        let (device, queue) = pipeline::request_device().await?;
        let (pipeline, bind_group_layout) = pipeline::create_pipeline(&device)?;

        Ok(Self {
            device,
            queue,
            pipeline,
            bind_group_layout,
        })
    }

    /// Returns true — GPU is available if this struct was successfully constructed.
    pub fn gpu_available(&self) -> bool {
        true
    }

    /// Dispatch the resonance kernel on the GPU.
    ///
    /// Accepts a slice of AOCSignals and a jitter vector, dispatches the WGSL
    /// compute shader, and returns the output phase buffer.
    ///
    /// Supports up to 16,777,216 (4096×4096) cells per dispatch.
    pub async fn dispatch_resonance(
        &self,
        signals: &[AOCSignal],
        jitter: Vec2,
    ) -> Result<Vec<f32>, PhiMlError> {
        dispatch::dispatch_resonance(
            &self.device,
            &self.queue,
            &self.pipeline,
            &self.bind_group_layout,
            signals,
            jitter,
        )
        .await
    }

    /// Get a reference to the wgpu device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Get a reference to the wgpu queue.
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
}

/// Dispatch resonance computation, preferring GPU but falling back to CPU.
///
/// This is the primary entry point for PhiFlyEngine to compute resonance.
/// If `backend` is `Some`, uses GPU dispatch. Otherwise, uses the CPU path.
#[cfg(feature = "gpu")]
pub async fn dispatch_resonance_with_fallback(
    backend: Option<&ComputeBackend>,
    signals: &[AOCSignal],
    jitter: Vec2,
) -> Vec<f32> {
    if let Some(gpu) = backend {
        match gpu.dispatch_resonance(signals, jitter).await {
            Ok(results) => results,
            Err(_) => {
                // GPU dispatch failed, fall back to CPU
                cpu_resonance_batch(signals, jitter)
            }
        }
    } else {
        // No GPU backend available, use CPU
        cpu_resonance_batch(signals, jitter)
    }
}
