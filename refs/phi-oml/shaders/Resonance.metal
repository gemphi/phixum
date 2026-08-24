// Resonance.metal — Reference artifact (not compiled).
//
// This file is retained as a reference for the original Metal shader implementation.
// The portable WGSL equivalent is in resonance.wgsl and produces output values
// within 1e-5 absolute difference of this Metal kernel for identical inputs.
//
// The actual compute backend now uses wgpu with the WGSL shader for cross-platform
// GPU dispatch (Vulkan, Metal, DX12, WebGPU).
