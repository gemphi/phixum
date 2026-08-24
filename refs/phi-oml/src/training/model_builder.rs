//! Model architecture builder for the CreateML-equivalent training pipeline.
//!
//! Provides `ModelBuilder` for defining model architectures (layers, activations,
//! loss functions, optimizers) and `TrainableModel` as the validated output ready
//! for training.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use phi_oml::training::model_builder::*;
//!
//! let model = ModelBuilder::new()
//!     .add_layer(LayerDef {
//!         layer_type: LayerType::Dense { input_dim: 784, output_dim: 128 },
//!         activation: Some(ActivationType::ReLU),
//!     })
//!     .add_layer(LayerDef {
//!         layer_type: LayerType::Dense { input_dim: 128, output_dim: 10 },
//!         activation: Some(ActivationType::Softmax),
//!     })
//!     .loss(LossFunction::CrossEntropy)
//!     .optimizer(OptimizerConfig::Adam {
//!         lr: 0.001,
//!         beta1: 0.9,
//!         beta2: 0.999,
//!         epsilon: 1e-8,
//!     })
//!     .build()
//!     .unwrap();
//! ```

use crate::error::PhiMlError;

// ─── Layer Types ────────────────────────────────────────────────────────────

/// Supported layer types for model architecture definition.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum LayerType {
    /// Fully-connected (dense) layer.
    Dense {
        /// Number of input dimensions.
        input_dim: usize,
        /// Number of output dimensions.
        output_dim: usize,
    },
    /// 2D convolution layer.
    Conv2D {
        /// Number of input channels.
        in_channels: usize,
        /// Number of output channels.
        out_channels: usize,
        /// Kernel size (square kernel).
        kernel_size: usize,
    },
    /// Long Short-Term Memory recurrent layer.
    LSTM {
        /// Input feature size.
        input_size: usize,
        /// Hidden state size.
        hidden_size: usize,
    },
    /// Embedding layer for discrete token inputs.
    Embedding {
        /// Vocabulary size (number of unique tokens).
        vocab_size: usize,
        /// Embedding dimension.
        embed_dim: usize,
    },
}

impl LayerType {
    /// Returns the output dimension of this layer type.
    ///
    /// For Dense, this is `output_dim`.
    /// For Conv2D, this is `out_channels` (spatial dims depend on input).
    /// For LSTM, this is `hidden_size`.
    /// For Embedding, this is `embed_dim`.
    pub fn output_dim(&self) -> usize {
        match self {
            LayerType::Dense { output_dim, .. } => *output_dim,
            LayerType::Conv2D { out_channels, .. } => *out_channels,
            LayerType::LSTM { hidden_size, .. } => *hidden_size,
            LayerType::Embedding { embed_dim, .. } => *embed_dim,
        }
    }

    /// Returns the input dimension of this layer type.
    ///
    /// For Dense, this is `input_dim`.
    /// For Conv2D, this is `in_channels`.
    /// For LSTM, this is `input_size`.
    /// For Embedding, this is `vocab_size`.
    pub fn input_dim(&self) -> usize {
        match self {
            LayerType::Dense { input_dim, .. } => *input_dim,
            LayerType::Conv2D { in_channels, .. } => *in_channels,
            LayerType::LSTM { input_size, .. } => *input_size,
            LayerType::Embedding { vocab_size, .. } => *vocab_size,
        }
    }
}

// ─── Activation Types ───────────────────────────────────────────────────────

/// Activation function types for model layers.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ActivationType {
    /// Rectified Linear Unit: max(0, x)
    ReLU,
    /// Sigmoid: 1 / (1 + exp(-x))
    Sigmoid,
    /// Hyperbolic tangent
    Tanh,
    /// Softmax normalization (typically used on the output layer)
    Softmax,
    /// Gaussian Error Linear Unit
    GELU,
}

impl ActivationType {
    /// Apply the activation function element-wise to a single f32 value.
    ///
    /// Note: For Softmax, this applies the identity since softmax requires
    /// the full vector context. Use `apply_slice` for Softmax.
    pub fn apply(&self, x: f32) -> f32 {
        match self {
            ActivationType::ReLU => x.max(0.0),
            ActivationType::Sigmoid => 1.0 / (1.0 + (-x).exp()),
            ActivationType::Tanh => x.tanh(),
            ActivationType::Softmax => x, // softmax requires full vector; use apply_slice
            ActivationType::GELU => {
                // Approximation: 0.5 * x * (1 + tanh(sqrt(2/pi) * (x + 0.044715 * x^3)))
                let sqrt_2_over_pi = (2.0f32 / std::f32::consts::PI).sqrt();
                0.5 * x * (1.0 + (sqrt_2_over_pi * (x + 0.044715 * x * x * x)).tanh())
            }
        }
    }

    /// Apply the activation function to a slice of f32 values, returning a new Vec.
    ///
    /// For Softmax, this computes the numerically stable softmax over the entire slice.
    /// For other activations, this applies the function element-wise.
    pub fn apply_slice(&self, input: &[f32]) -> Vec<f32> {
        match self {
            ActivationType::Softmax => {
                if input.is_empty() {
                    return Vec::new();
                }
                let max_val = input.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
                let exp_vals: Vec<f32> = input.iter().map(|&x| (x - max_val).exp()).collect();
                let sum: f32 = exp_vals.iter().sum();
                exp_vals.iter().map(|&e| e / sum).collect()
            }
            _ => input.iter().map(|&x| self.apply(x)).collect(),
        }
    }
}

// ─── Loss Functions ─────────────────────────────────────────────────────────

/// Supported loss functions for training.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum LossFunction {
    /// Mean Squared Error loss.
    MSE,
    /// Cross-Entropy loss (for classification).
    CrossEntropy,
    /// Huber loss (smooth L1) with configurable delta threshold.
    HuberLoss { delta: f32 },
}

// ─── Optimizer Configuration ────────────────────────────────────────────────

/// Optimizer configuration for training.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum OptimizerConfig {
    /// Stochastic Gradient Descent with momentum.
    SGD {
        /// Learning rate.
        lr: f32,
        /// Momentum factor.
        momentum: f32,
    },
    /// Adam optimizer.
    Adam {
        /// Learning rate.
        lr: f32,
        /// Exponential decay rate for first moment estimates.
        beta1: f32,
        /// Exponential decay rate for second moment estimates.
        beta2: f32,
        /// Small constant for numerical stability.
        epsilon: f32,
    },
    /// AdamW optimizer (Adam with decoupled weight decay).
    AdamW {
        /// Learning rate.
        lr: f32,
        /// Exponential decay rate for first moment estimates.
        beta1: f32,
        /// Exponential decay rate for second moment estimates.
        beta2: f32,
        /// Small constant for numerical stability.
        epsilon: f32,
        /// Weight decay coefficient.
        weight_decay: f32,
    },
}

// ─── Layer Definition ───────────────────────────────────────────────────────

/// A layer definition combining a layer type with an optional activation function.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerDef {
    /// The type and configuration of this layer.
    pub layer_type: LayerType,
    /// Optional activation function applied after this layer.
    pub activation: Option<ActivationType>,
}

// ─── Model Builder ──────────────────────────────────────────────────────────

/// Builder for defining model architectures.
///
/// Use the builder pattern to add layers, set the loss function, and configure
/// the optimizer. Call `build()` to validate the architecture and produce a
/// `TrainableModel`.
#[derive(Debug, Clone)]
pub struct ModelBuilder {
    layers: Vec<LayerDef>,
    loss: Option<LossFunction>,
    optimizer: Option<OptimizerConfig>,
}

impl ModelBuilder {
    /// Create a new empty model builder.
    pub fn new() -> Self {
        Self {
            layers: Vec::new(),
            loss: None,
            optimizer: None,
        }
    }

    /// Add a layer definition to the model architecture.
    pub fn add_layer(mut self, layer_def: LayerDef) -> Self {
        self.layers.push(layer_def);
        self
    }

    /// Set the loss function for training.
    pub fn loss(mut self, loss: LossFunction) -> Self {
        self.loss = Some(loss);
        self
    }

    /// Set the optimizer configuration for training.
    pub fn optimizer(mut self, optimizer: OptimizerConfig) -> Self {
        self.optimizer = Some(optimizer);
        self
    }

    /// Build the model, validating layer dimension compatibility.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if:
    /// - No layers have been added
    /// - No loss function has been set
    /// - No optimizer has been configured
    /// - Adjacent Dense layers have incompatible dimensions (output_dim of layer N
    ///   must equal input_dim of layer N+1)
    pub fn build(self) -> Result<TrainableModel, PhiMlError> {
        if self.layers.is_empty() {
            return Err(PhiMlError::Config {
                operation: "ModelBuilder::build".to_string(),
                message: "Model must have at least one layer".to_string(),
            });
        }

        let loss = self.loss.ok_or_else(|| PhiMlError::Config {
            operation: "ModelBuilder::build".to_string(),
            message: "Loss function must be set before building".to_string(),
        })?;

        let optimizer = self.optimizer.ok_or_else(|| PhiMlError::Config {
            operation: "ModelBuilder::build".to_string(),
            message: "Optimizer must be set before building".to_string(),
        })?;

        // Validate layer dimension compatibility for adjacent layers
        for i in 0..self.layers.len() - 1 {
            let current = &self.layers[i];
            let next = &self.layers[i + 1];

            // Only validate dimension compatibility between layers that have
            // clear input/output dimension semantics (Dense→Dense, Dense→LSTM, etc.)
            if let Some(mismatch) = check_dimension_compatibility(current, next, i) {
                return Err(mismatch);
            }
        }

        // Compute total parameter count and initialize parameters vector
        let parameters = compute_parameters(&self.layers);

        Ok(TrainableModel {
            layers: self.layers,
            loss,
            optimizer,
            parameters,
        })
    }
}

impl Default for ModelBuilder {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Trainable Model ────────────────────────────────────────────────────────

/// A fully-defined model ready for training.
///
/// Created by `ModelBuilder::build()` after validation. Holds the validated
/// layer definitions, loss function, optimizer configuration, and a flat
/// parameter vector for all trainable weights.
#[derive(Debug, Clone)]
pub struct TrainableModel {
    /// Validated layer definitions.
    pub layers: Vec<LayerDef>,
    /// Loss function for computing training loss.
    pub loss: LossFunction,
    /// Optimizer configuration for parameter updates.
    pub optimizer: OptimizerConfig,
    /// Flat vector of all trainable parameters (weights and biases).
    pub parameters: Vec<f32>,
}

// ─── Helper Functions ───────────────────────────────────────────────────────

/// Check dimension compatibility between two adjacent layers.
/// Returns `Some(PhiMlError)` if there's a mismatch, `None` if compatible.
fn check_dimension_compatibility(
    current: &LayerDef,
    next: &LayerDef,
    layer_index: usize,
) -> Option<PhiMlError> {
    let current_output = current.layer_type.output_dim();
    let next_input = next.layer_type.input_dim();

    // For Dense→Dense connections, output_dim must match input_dim
    // For other combinations, we check where it makes sense
    let should_check = matches!(
        (&current.layer_type, &next.layer_type),
        (LayerType::Dense { .. }, LayerType::Dense { .. })
            | (LayerType::Dense { .. }, LayerType::LSTM { .. })
            | (LayerType::LSTM { .. }, LayerType::Dense { .. })
            | (LayerType::Embedding { .. }, LayerType::Dense { .. })
            | (LayerType::Embedding { .. }, LayerType::LSTM { .. })
    );

    if should_check && current_output != next_input {
        Some(PhiMlError::Config {
            operation: "ModelBuilder::build".to_string(),
            message: format!(
                "Layer dimension mismatch: layer {} output_dim ({}) != layer {} input_dim ({})",
                layer_index,
                current_output,
                layer_index + 1,
                next_input,
            ),
        })
    } else {
        None
    }
}

/// Compute the total number of trainable parameters for the given layers
/// and return a zero-initialized parameter vector.
fn compute_parameters(layers: &[LayerDef]) -> Vec<f32> {
    let total_params: usize = layers
        .iter()
        .map(|layer_def| match &layer_def.layer_type {
            LayerType::Dense {
                input_dim,
                output_dim,
            } => {
                // weights: input_dim * output_dim + bias: output_dim
                input_dim * output_dim + output_dim
            }
            LayerType::Conv2D {
                in_channels,
                out_channels,
                kernel_size,
            } => {
                // weights: out_channels * in_channels * kernel_size * kernel_size + bias: out_channels
                out_channels * in_channels * kernel_size * kernel_size + out_channels
            }
            LayerType::LSTM {
                input_size,
                hidden_size,
            } => {
                // 4 gates, each with input and hidden weights + bias
                // weights_ih: 4 * hidden_size * input_size
                // weights_hh: 4 * hidden_size * hidden_size
                // bias: 4 * hidden_size * 2
                4 * hidden_size * input_size + 4 * hidden_size * hidden_size + 8 * hidden_size
            }
            LayerType::Embedding {
                vocab_size,
                embed_dim,
            } => {
                // embedding matrix: vocab_size * embed_dim
                vocab_size * embed_dim
            }
        })
        .sum();

    vec![0.0; total_params]
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_builder_new_is_empty() {
        let builder = ModelBuilder::new();
        assert!(builder.layers.is_empty());
        assert!(builder.loss.is_none());
        assert!(builder.optimizer.is_none());
    }

    #[test]
    fn test_model_builder_add_layer() {
        let builder = ModelBuilder::new().add_layer(LayerDef {
            layer_type: LayerType::Dense {
                input_dim: 784,
                output_dim: 128,
            },
            activation: Some(ActivationType::ReLU),
        });
        assert_eq!(builder.layers.len(), 1);
    }

    #[test]
    fn test_model_builder_build_success() {
        let model = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 784,
                    output_dim: 128,
                },
                activation: Some(ActivationType::ReLU),
            })
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 128,
                    output_dim: 10,
                },
                activation: Some(ActivationType::Softmax),
            })
            .loss(LossFunction::CrossEntropy)
            .optimizer(OptimizerConfig::Adam {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            })
            .build();

        assert!(model.is_ok());
        let model = model.unwrap();
        assert_eq!(model.layers.len(), 2);
        assert_eq!(model.loss, LossFunction::CrossEntropy);
        // Parameters: (784*128 + 128) + (128*10 + 10) = 100480 + 1290 = 101770
        assert_eq!(model.parameters.len(), 784 * 128 + 128 + 128 * 10 + 10);
    }

    #[test]
    fn test_model_builder_build_no_layers() {
        let result = ModelBuilder::new()
            .loss(LossFunction::MSE)
            .optimizer(OptimizerConfig::SGD {
                lr: 0.01,
                momentum: 0.9,
            })
            .build();

        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("at least one layer"));
        }
    }

    #[test]
    fn test_model_builder_build_no_loss() {
        let result = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 10,
                    output_dim: 5,
                },
                activation: None,
            })
            .optimizer(OptimizerConfig::SGD {
                lr: 0.01,
                momentum: 0.9,
            })
            .build();

        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("Loss function"));
        }
    }

    #[test]
    fn test_model_builder_build_no_optimizer() {
        let result = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 10,
                    output_dim: 5,
                },
                activation: None,
            })
            .loss(LossFunction::MSE)
            .build();

        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("Optimizer"));
        }
    }

    #[test]
    fn test_model_builder_dimension_mismatch() {
        let result = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 784,
                    output_dim: 128,
                },
                activation: Some(ActivationType::ReLU),
            })
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 64, // mismatch: should be 128
                    output_dim: 10,
                },
                activation: None,
            })
            .loss(LossFunction::CrossEntropy)
            .optimizer(OptimizerConfig::Adam {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            })
            .build();

        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("dimension mismatch"));
        }
    }

    #[test]
    fn test_model_builder_conv2d_layer() {
        let model = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Conv2D {
                    in_channels: 3,
                    out_channels: 32,
                    kernel_size: 3,
                },
                activation: Some(ActivationType::ReLU),
            })
            .loss(LossFunction::CrossEntropy)
            .optimizer(OptimizerConfig::SGD {
                lr: 0.01,
                momentum: 0.9,
            })
            .build();

        assert!(model.is_ok());
        let model = model.unwrap();
        // Parameters: 32 * 3 * 3 * 3 + 32 = 864 + 32 = 896
        assert_eq!(model.parameters.len(), 32 * 3 * 3 * 3 + 32);
    }

    #[test]
    fn test_model_builder_lstm_layer() {
        let model = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::LSTM {
                    input_size: 128,
                    hidden_size: 64,
                },
                activation: None,
            })
            .loss(LossFunction::MSE)
            .optimizer(OptimizerConfig::AdamW {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
                weight_decay: 0.01,
            })
            .build();

        assert!(model.is_ok());
        let model = model.unwrap();
        // Parameters: 4*64*128 + 4*64*64 + 8*64 = 32768 + 16384 + 512 = 49664
        assert_eq!(
            model.parameters.len(),
            4 * 64 * 128 + 4 * 64 * 64 + 8 * 64
        );
    }

    #[test]
    fn test_model_builder_embedding_layer() {
        let model = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Embedding {
                    vocab_size: 10000,
                    embed_dim: 256,
                },
                activation: None,
            })
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 256,
                    output_dim: 10,
                },
                activation: Some(ActivationType::Softmax),
            })
            .loss(LossFunction::CrossEntropy)
            .optimizer(OptimizerConfig::Adam {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            })
            .build();

        assert!(model.is_ok());
        let model = model.unwrap();
        // Parameters: 10000*256 + (256*10 + 10) = 2560000 + 2570 = 2562570
        assert_eq!(model.parameters.len(), 10000 * 256 + 256 * 10 + 10);
    }

    #[test]
    fn test_layer_type_output_dim() {
        assert_eq!(
            LayerType::Dense {
                input_dim: 10,
                output_dim: 5
            }
            .output_dim(),
            5
        );
        assert_eq!(
            LayerType::Conv2D {
                in_channels: 3,
                out_channels: 32,
                kernel_size: 3
            }
            .output_dim(),
            32
        );
        assert_eq!(
            LayerType::LSTM {
                input_size: 128,
                hidden_size: 64
            }
            .output_dim(),
            64
        );
        assert_eq!(
            LayerType::Embedding {
                vocab_size: 1000,
                embed_dim: 128
            }
            .output_dim(),
            128
        );
    }

    #[test]
    fn test_layer_type_input_dim() {
        assert_eq!(
            LayerType::Dense {
                input_dim: 10,
                output_dim: 5
            }
            .input_dim(),
            10
        );
        assert_eq!(
            LayerType::Conv2D {
                in_channels: 3,
                out_channels: 32,
                kernel_size: 3
            }
            .input_dim(),
            3
        );
        assert_eq!(
            LayerType::LSTM {
                input_size: 128,
                hidden_size: 64
            }
            .input_dim(),
            128
        );
        assert_eq!(
            LayerType::Embedding {
                vocab_size: 1000,
                embed_dim: 128
            }
            .input_dim(),
            1000
        );
    }

    #[test]
    fn test_all_activation_types() {
        // Verify all activation types can be constructed
        let activations = [
            ActivationType::ReLU,
            ActivationType::Sigmoid,
            ActivationType::Tanh,
            ActivationType::Softmax,
            ActivationType::GELU,
        ];
        assert_eq!(activations.len(), 5);
    }

    #[test]
    fn test_all_loss_functions() {
        let losses = [
            LossFunction::MSE,
            LossFunction::CrossEntropy,
            LossFunction::HuberLoss { delta: 1.0 },
        ];
        assert_eq!(losses.len(), 3);
    }

    #[test]
    fn test_all_optimizer_configs() {
        let optimizers = [
            OptimizerConfig::SGD {
                lr: 0.01,
                momentum: 0.9,
            },
            OptimizerConfig::Adam {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            },
            OptimizerConfig::AdamW {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
                weight_decay: 0.01,
            },
        ];
        assert_eq!(optimizers.len(), 3);
    }

    #[test]
    fn test_embedding_to_lstm_compatible() {
        let model = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Embedding {
                    vocab_size: 5000,
                    embed_dim: 128,
                },
                activation: None,
            })
            .add_layer(LayerDef {
                layer_type: LayerType::LSTM {
                    input_size: 128,
                    hidden_size: 64,
                },
                activation: None,
            })
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 64,
                    output_dim: 10,
                },
                activation: Some(ActivationType::Softmax),
            })
            .loss(LossFunction::CrossEntropy)
            .optimizer(OptimizerConfig::Adam {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            })
            .build();

        assert!(model.is_ok());
    }

    #[test]
    fn test_embedding_to_lstm_incompatible() {
        let result = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Embedding {
                    vocab_size: 5000,
                    embed_dim: 128,
                },
                activation: None,
            })
            .add_layer(LayerDef {
                layer_type: LayerType::LSTM {
                    input_size: 64, // mismatch: embed_dim is 128
                    hidden_size: 32,
                },
                activation: None,
            })
            .loss(LossFunction::CrossEntropy)
            .optimizer(OptimizerConfig::Adam {
                lr: 0.001,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            })
            .build();

        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("dimension mismatch"));
        }
    }

    #[test]
    fn test_huber_loss_delta() {
        let model = ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 10,
                    output_dim: 1,
                },
                activation: None,
            })
            .loss(LossFunction::HuberLoss { delta: 0.5 })
            .optimizer(OptimizerConfig::SGD {
                lr: 0.01,
                momentum: 0.0,
            })
            .build();

        assert!(model.is_ok());
        let model = model.unwrap();
        assert_eq!(model.loss, LossFunction::HuberLoss { delta: 0.5 });
    }
}
