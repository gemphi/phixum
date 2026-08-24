//! Compute device selection for tensor operations.
//!
//! Provides a [`ComputeDevice`] enum that selects between CPU and GPU execution
//! backends. The [`ComputeDevice::resolve`] method probes for wgpu adapter
//! availability and falls back to CPU when no GPU is found.

use serde::{Deserialize, Serialize};

/// Execution backend for tensor operations.
///
/// Selects whether tensor computations run on the CPU or GPU. Use
/// [`ComputeDevice::resolve`] to automatically detect GPU availability
/// and fall back to CPU when hardware is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ComputeDevice {
    /// CPU-only computation (always available).
    Cpu,
    /// GPU computation via wgpu (requires compatible hardware).
    Gpu,
}

impl ComputeDevice {
    /// Resolve the preferred compute device synchronously.
    ///
    /// Probes for wgpu adapter availability using a blocking runtime.
    /// Returns [`ComputeDevice::Gpu`] if a compatible adapter is found,
    /// otherwise falls back to [`ComputeDevice::Cpu`].
    ///
    /// This is the primary entry point for selecting a compute device in
    /// synchronous contexts. For async contexts, use [`ComputeDevice::resolve_async`].
    pub fn resolve() -> Self {
        if gpu_available() {
            Self::Gpu
        } else {
            Self::Cpu
        }
    }

    /// Resolve the preferred compute device asynchronously.
    ///
    /// Requests a wgpu adapter without blocking. Returns [`ComputeDevice::Gpu`]
    /// if a compatible adapter is found, otherwise falls back to
    /// [`ComputeDevice::Cpu`].
    #[cfg(feature = "gpu")]
    pub async fn resolve_async() -> Self {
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
            .await;

        match adapter {
            Some(_) => Self::Gpu,
            None => Self::Cpu,
        }
    }

    /// Returns `true` if this device is [`ComputeDevice::Gpu`].
    pub fn is_gpu(self) -> bool {
        matches!(self, Self::Gpu)
    }

    /// Returns `true` if this device is [`ComputeDevice::Cpu`].
    pub fn is_cpu(self) -> bool {
        matches!(self, Self::Cpu)
    }
}

impl Default for ComputeDevice {
    fn default() -> Self {
        Self::Cpu
    }
}

/// Synchronously check whether a GPU adapter is available via wgpu.
///
/// Creates a wgpu instance and attempts to request an adapter using a
/// blocking tokio runtime. Returns `true` if at least one compatible
/// adapter is found.
///
/// # Note
///
/// When the `gpu` feature is not enabled, this always returns `false`.
pub fn gpu_available() -> bool {
    #[cfg(feature = "gpu")]
    {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        // Block on the async adapter request using a dedicated tokio runtime.
        // We create a new runtime to avoid conflicts with any existing runtime.
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(_) => return false,
        };

        rt.block_on(async {
            instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: None,
                    force_fallback_adapter: false,
                })
                .await
                .is_some()
        })
    }

    #[cfg(not(feature = "gpu"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_device_default_is_cpu() {
        assert_eq!(ComputeDevice::default(), ComputeDevice::Cpu);
    }

    #[test]
    fn compute_device_equality() {
        assert_eq!(ComputeDevice::Cpu, ComputeDevice::Cpu);
        assert_eq!(ComputeDevice::Gpu, ComputeDevice::Gpu);
        assert_ne!(ComputeDevice::Cpu, ComputeDevice::Gpu);
    }

    #[test]
    fn gpu_available_returns_bool() {
        // This test just verifies the function runs without panicking.
        // The actual result depends on the hardware environment.
        let _available = gpu_available();
    }

    #[test]
    fn resolve_returns_valid_device() {
        // Sync resolve should return either Cpu or Gpu depending on hardware.
        let device = ComputeDevice::resolve();
        assert!(device == ComputeDevice::Cpu || device == ComputeDevice::Gpu);
    }

    #[cfg(feature = "gpu")]
    #[tokio::test]
    async fn resolve_async_returns_valid_device() {
        let device = ComputeDevice::resolve_async().await;
        // Should be either Cpu or Gpu depending on hardware
        assert!(device == ComputeDevice::Cpu || device == ComputeDevice::Gpu);
    }

    #[test]
    fn resolve_consistent_with_gpu_available() {
        // resolve() should return Gpu iff gpu_available() is true
        let device = ComputeDevice::resolve();
        let available = gpu_available();
        if available {
            assert_eq!(device, ComputeDevice::Gpu);
        } else {
            assert_eq!(device, ComputeDevice::Cpu);
        }
    }

    #[test]
    fn is_gpu_and_is_cpu_helpers() {
        assert!(ComputeDevice::Gpu.is_gpu());
        assert!(!ComputeDevice::Gpu.is_cpu());
        assert!(ComputeDevice::Cpu.is_cpu());
        assert!(!ComputeDevice::Cpu.is_gpu());
    }
}
