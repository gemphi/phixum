//! Portable training graph with autograd and optimizers.
//!
//! This module provides a pure-Rust training infrastructure replacing Apple MLCompute.
//! It includes differentiable tensors, reverse-mode automatic differentiation,
//! layer abstractions, and optimizers (SGD, Adam, AdamW).
//!
//! ## Feature Gating
//!
//! This module is gated behind `#[cfg(feature = "training")]`. When the `training`
//! feature is disabled:
//! - Forward-pass inference through layers still works (via the `layer` module)
//! - Gradient tracking, optimizer, and backpropagation are excluded
//!
//! ## Usage
//!
//! ```rust,ignore
//! use phi_oml::training::{Tensor, Layer, Optimizer};
//!
//! // Create a tensor with gradient tracking
//! let x = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2])?.with_grad();
//!
//! // Create a fully-connected layer
//! let layer = Layer::fully_connected(2, 3)?;
//! let output = layer.forward(&x)?;
//!
//! // Create an optimizer
//! let mut opt = Optimizer::adam(0.001, 0.9, 0.999, 1e-8);
//! ```

// Tensor primitives — always available when training feature is enabled
pub mod tensor;

// Layer abstractions — forward pass always available
pub mod layer;

// Reverse-mode automatic differentiation
pub mod autograd;

// Optimizers (SGD, Adam, AdamW)
pub mod optimizer;

// PhiFly-specific training nodes
pub mod phifly_trainer;

// Model architecture builder (CreateML-equivalent pipeline)
pub mod model_builder;

// Data loading utilities (batching, shuffling)
pub mod data_loader;

// Training session orchestration (epochs, validation, early stopping)
pub mod session;

// Extended MLCompute layers (pooling, padding, upsampling, etc.)
pub mod layers;

// GPU dispatch stubs for tensor operations
#[cfg(feature = "gpu")]
pub mod gpu_dispatch;

// ─── Public re-exports ──────────────────────────────────────────────────────

pub use autograd::ComputationGraph;
pub use layers::{MLCPaddingLayer, MLCPoolingDescriptor, MLCPoolingLayer, MLCUpsampleLayer, PaddingMode, PoolingType, UpsampleMode};
pub use data_loader::{Batch, DataLoader, InMemoryDataLoader};
pub use layer::{ActivationType, Layer};
pub use optimizer::Optimizer;
pub use model_builder::{
    ActivationType as ModelActivationType, LayerDef, LayerType, LossFunction, ModelBuilder,
    OptimizerConfig, TrainableModel,
};
pub use phifly_trainer::{
    complex_phase_gradient, resonance_loss, temporal_decay_node, PhiFlyTrainer, TrainingSample,
};
pub use session::{EpochReport, LrSchedule, TrainingConfig, TrainingSession};
pub use tensor::Tensor;
