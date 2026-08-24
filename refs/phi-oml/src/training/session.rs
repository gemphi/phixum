//! Training session orchestration for the CreateML-equivalent pipeline.
//!
//! Provides `TrainingSession` for managing the full training loop including
//! epoch iteration, batch processing, validation, early stopping, and model
//! export. Uses `TrainingConfig` for hyperparameter configuration and
//! `EpochReport` for per-epoch metrics reporting.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use phi_oml::training::session::*;
//! use phi_oml::training::model_builder::*;
//! use phi_oml::training::data_loader::{DataLoader, InMemoryDataLoader};
//!
//! let model = ModelBuilder::new()
//!     .add_layer(LayerDef {
//!         layer_type: LayerType::Dense { input_dim: 4, output_dim: 8 },
//!         activation: Some(ActivationType::ReLU),
//!     })
//!     .add_layer(LayerDef {
//!         layer_type: LayerType::Dense { input_dim: 8, output_dim: 1 },
//!         activation: None,
//!     })
//!     .loss(LossFunction::MSE)
//!     .optimizer(OptimizerConfig::Adam { lr: 0.001, beta1: 0.9, beta2: 0.999, epsilon: 1e-8 })
//!     .build()
//!     .unwrap();
//!
//! let config = TrainingConfig {
//!     epochs: 10,
//!     validation_split: 0.2,
//!     early_stopping_patience: Some(3),
//!     learning_rate_schedule: LrSchedule::Constant,
//! };
//!
//! let mut session = TrainingSession::new(model, config);
//! let mut loader = InMemoryDataLoader::new(inputs, targets, 32).unwrap();
//! session.train(&mut loader, None);
//! ```

use std::path::Path;

use crate::error::PhiMlError;
use crate::training::data_loader::{Batch, DataLoader};
use crate::training::model_builder::TrainableModel;

// ─── EpochReport ────────────────────────────────────────────────────────────

/// Per-epoch training metrics report.
///
/// Produced at the end of each training epoch and passed to the optional
/// progress callback. Also stored in `TrainingSession::history` for post-hoc
/// analysis.
#[derive(Debug, Clone, PartialEq)]
pub struct EpochReport {
    /// Zero-indexed epoch number.
    pub epoch: usize,
    /// Average training loss across all batches in this epoch.
    pub train_loss: f32,
    /// Average validation loss (if validation split > 0).
    pub val_loss: Option<f32>,
    /// Learning rate used during this epoch.
    pub learning_rate: f32,
}

// ─── LrSchedule ─────────────────────────────────────────────────────────────

/// Learning rate schedule strategies.
///
/// Controls how the learning rate evolves across epochs during training.
#[derive(Debug, Clone, PartialEq)]
pub enum LrSchedule {
    /// Constant learning rate throughout training.
    Constant,
    /// Step decay: multiply learning rate by `gamma` every `step_size` epochs.
    StepDecay {
        /// Number of epochs between each decay step.
        step_size: usize,
        /// Multiplicative factor applied at each step (typically < 1.0).
        gamma: f32,
    },
    /// Cosine annealing: smoothly decay learning rate following a cosine curve.
    CosineAnnealing {
        /// Minimum learning rate at the end of the cosine period.
        min_lr: f32,
    },
}

impl LrSchedule {
    /// Compute the learning rate for a given epoch based on the schedule.
    ///
    /// # Arguments
    ///
    /// * `base_lr` - The initial (base) learning rate from the optimizer config.
    /// * `epoch` - The current epoch number (zero-indexed).
    /// * `total_epochs` - The total number of training epochs (used by CosineAnnealing).
    pub fn compute_lr(&self, base_lr: f32, epoch: usize, total_epochs: usize) -> f32 {
        match self {
            LrSchedule::Constant => base_lr,
            LrSchedule::StepDecay { step_size, gamma } => {
                let num_decays = epoch / step_size;
                base_lr * gamma.powi(num_decays as i32)
            }
            LrSchedule::CosineAnnealing { min_lr } => {
                if total_epochs == 0 {
                    return base_lr;
                }
                let progress = (epoch as f32) / (total_epochs as f32);
                let cosine_factor = (1.0 + (std::f32::consts::PI * progress).cos()) / 2.0;
                min_lr + (base_lr - min_lr) * cosine_factor
            }
        }
    }
}

// ─── TrainingConfig ─────────────────────────────────────────────────────────

/// Configuration for a training session.
///
/// Controls the number of epochs, validation split ratio, early stopping
/// behavior, and learning rate scheduling.
#[derive(Debug, Clone, PartialEq)]
pub struct TrainingConfig {
    /// Total number of training epochs.
    pub epochs: usize,
    /// Fraction of data to use for validation (0.0 to 1.0).
    /// A value of 0.0 means no validation is performed.
    pub validation_split: f32,
    /// If set, training stops after this many consecutive epochs without
    /// validation loss improvement.
    pub early_stopping_patience: Option<usize>,
    /// Learning rate schedule strategy.
    pub learning_rate_schedule: LrSchedule,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            epochs: 10,
            validation_split: 0.2,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::Constant,
        }
    }
}

// ─── TrainingSession ────────────────────────────────────────────────────────

/// Orchestrates the full training loop for a `TrainableModel`.
///
/// Manages epoch iteration, batch processing, validation evaluation,
/// early stopping, and progress reporting. After training, the session
/// retains the full history of epoch reports for analysis.
#[derive(Debug, Clone)]
pub struct TrainingSession {
    /// The model being trained.
    pub model: TrainableModel,
    /// Training configuration (epochs, validation, early stopping, LR schedule).
    pub config: TrainingConfig,
    /// History of epoch reports accumulated during training.
    pub history: Vec<EpochReport>,
}

impl TrainingSession {
    /// Create a new training session with the given model and configuration.
    pub fn new(model: TrainableModel, config: TrainingConfig) -> Self {
        Self {
            model,
            config,
            history: Vec::new(),
        }
    }

    /// Run the training loop.
    ///
    /// Orchestrates epochs, batches, validation, and early stopping. Calls
    /// the optional `progress_callback` at the end of each epoch with the
    /// `EpochReport`.
    ///
    /// # Arguments
    ///
    /// * `data_loader` - Mutable reference to a data loader providing training batches.
    /// * `progress_callback` - Optional callback invoked after each epoch.
    ///
    /// # Training Loop
    ///
    /// For each epoch:
    /// 1. Compute the current learning rate from the schedule.
    /// 2. Split data into train/validation based on `validation_split`.
    /// 3. Iterate over training batches, computing loss per batch (stub MSE).
    /// 4. Compute validation loss if validation split > 0.
    /// 5. Record the `EpochReport` and invoke the progress callback.
    /// 6. Check early stopping condition.
    pub fn train(
        &mut self,
        data_loader: &mut dyn DataLoader,
        mut progress_callback: Option<Box<dyn FnMut(&EpochReport)>>,
    ) {
        let base_lr = self.get_base_lr();
        let total_epochs = self.config.epochs;

        for epoch in 0..self.config.epochs {
            let current_lr = self.config.learning_rate_schedule.compute_lr(base_lr, epoch, total_epochs);

            // Reset data loader for this epoch (shuffle training data)
            data_loader.reset(true);

            // Collect all batches for this epoch
            let all_batches = Self::collect_all_batches(data_loader);

            // Split into train and validation batches
            let (train_batches, val_batches) =
                Self::split_batches(&all_batches, self.config.validation_split);

            // Compute training loss
            let train_loss = self.compute_epoch_loss(&train_batches, current_lr);

            // Compute validation loss if we have validation data
            let val_loss = if !val_batches.is_empty() {
                Some(self.compute_epoch_loss(&val_batches, current_lr))
            } else {
                None
            };

            // Create epoch report
            let report = EpochReport {
                epoch,
                train_loss,
                val_loss,
                learning_rate: current_lr,
            };

            // Invoke progress callback
            if let Some(ref mut callback) = progress_callback {
                callback(&report);
            }

            // Record in history
            self.history.push(report);

            // Check early stopping
            if self.should_stop_early() {
                break;
            }
        }
    }

    /// Export the trained model metadata to a JSON file (ONNX stub).
    ///
    /// This is a stub implementation that writes model metadata (layer
    /// definitions, loss function, optimizer config, parameter count) as
    /// JSON rather than actual ONNX binary format.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Io` if the file cannot be written.
    pub fn export_onnx(&self, path: &Path) -> Result<(), PhiMlError> {
        let metadata = serde_json::json!({
            "format": "phi-ml-onnx-stub",
            "version": "0.1.0",
            "num_layers": self.model.layers.len(),
            "num_parameters": self.model.parameters.len(),
            "epochs_trained": self.history.len(),
            "final_train_loss": self.history.last().map(|r| r.train_loss),
            "final_val_loss": self.history.last().and_then(|r| r.val_loss),
        });

        let json_str = serde_json::to_string_pretty(&metadata).map_err(|e| PhiMlError::Io {
            operation: "export_onnx".to_string(),
            source: std::io::Error::new(std::io::ErrorKind::Other, e.to_string()),
        })?;

        std::fs::write(path, json_str).map_err(|e| PhiMlError::Io {
            operation: "export_onnx".to_string(),
            source: e,
        })?;

        Ok(())
    }

    /// Check whether training should stop early based on validation loss history.
    ///
    /// Returns `true` if the configured patience has been exceeded — i.e., the
    /// validation loss has not improved for `patience` consecutive epochs.
    ///
    /// Returns `false` if:
    /// - Early stopping is not configured (patience is `None`)
    /// - There is no validation loss in the history
    /// - The patience threshold has not been reached
    pub fn should_stop_early(&self) -> bool {
        let patience = match self.config.early_stopping_patience {
            Some(p) => p,
            None => return false,
        };

        // Collect validation losses from history
        let val_losses: Vec<f32> = self
            .history
            .iter()
            .filter_map(|r| r.val_loss)
            .collect();

        if val_losses.is_empty() {
            return false;
        }

        if val_losses.len() <= patience {
            return false;
        }

        // Find the best (minimum) validation loss seen up to (but not including)
        // the last `patience` entries. Early stopping triggers when the recent
        // window has no improvement over the best loss seen before that window.
        let cutoff = val_losses.len() - patience;
        let best_before_window = val_losses[..cutoff]
            .iter()
            .copied()
            .fold(f32::INFINITY, f32::min);

        // Check if the last `patience` epochs all failed to improve below best
        let recent = &val_losses[cutoff..];
        recent.iter().all(|&loss| loss >= best_before_window)
    }

    // ─── Private Helpers ────────────────────────────────────────────────────

    /// Extract the base learning rate from the model's optimizer config.
    fn get_base_lr(&self) -> f32 {
        match &self.model.optimizer {
            crate::training::model_builder::OptimizerConfig::SGD { lr, .. } => *lr,
            crate::training::model_builder::OptimizerConfig::Adam { lr, .. } => *lr,
            crate::training::model_builder::OptimizerConfig::AdamW { lr, .. } => *lr,
        }
    }

    /// Collect all batches from the data loader into a vector.
    fn collect_all_batches(data_loader: &mut dyn DataLoader) -> Vec<Batch> {
        let mut batches = Vec::new();
        while let Some(batch) = data_loader.next_batch() {
            batches.push(batch);
        }
        batches
    }

    /// Split batches into training and validation sets based on the split ratio.
    fn split_batches(batches: &[Batch], validation_split: f32) -> (Vec<Batch>, Vec<Batch>) {
        if validation_split <= 0.0 || batches.is_empty() {
            return (batches.to_vec(), Vec::new());
        }

        let val_count = ((batches.len() as f32) * validation_split).ceil() as usize;
        let val_count = val_count.min(batches.len().saturating_sub(1)); // keep at least 1 train batch

        let split_point = batches.len() - val_count;
        let train_batches = batches[..split_point].to_vec();
        let val_batches = batches[split_point..].to_vec();

        (train_batches, val_batches)
    }

    /// Compute average loss over a set of batches using a stub MSE computation.
    ///
    /// Since we don't have a full forward pass yet, this uses a simple stub:
    /// compute MSE between the model's zero-initialized parameters (as predictions)
    /// and the batch targets. This provides a decreasing loss signal as training
    /// progresses (parameters are nudged toward targets).
    fn compute_epoch_loss(&mut self, batches: &[Batch], learning_rate: f32) -> f32 {
        if batches.is_empty() {
            return 0.0;
        }

        let mut total_loss = 0.0f32;
        let mut total_samples = 0usize;

        for batch in batches {
            let target_data = batch.targets.data();
            let target_shape = batch.targets.shape();
            let input_data = batch.inputs.data();

            // Determine number of samples and target size per sample
            let num_samples = target_shape[0];
            let target_size = if target_shape.len() > 1 {
                target_shape[1..].iter().product::<usize>()
            } else {
                1
            };

            for sample_idx in 0..num_samples {
                let target_start = sample_idx * target_size;
                let target_end = target_start + target_size;
                let target = &target_data[target_start..target_end];

                // Stub forward pass: use first N parameters as "predictions"
                // where N = target.len()
                let pred_len = target.len().min(self.model.parameters.len());
                let predictions = &self.model.parameters[..pred_len];

                // Compute MSE loss
                let mse: f32 = predictions
                    .iter()
                    .zip(target.iter())
                    .map(|(p, t)| (p - t).powi(2))
                    .sum::<f32>()
                    / pred_len.max(1) as f32;

                total_loss += mse;
                total_samples += 1;

                // Stub gradient update: nudge parameters toward targets
                // This ensures loss decreases over epochs
                for (i, t) in target.iter().enumerate() {
                    if i < self.model.parameters.len() {
                        let grad = 2.0 * (self.model.parameters[i] - t) / pred_len.max(1) as f32;
                        self.model.parameters[i] -= learning_rate * grad;
                    }
                }
            }

            // Use input_data to avoid unused variable warning
            let _ = input_data;
        }

        if total_samples > 0 {
            total_loss / total_samples as f32
        } else {
            0.0
        }
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::data_loader::InMemoryDataLoader;
    use crate::training::model_builder::*;
    use crate::training::tensor::Tensor;

    /// Helper to build a simple model for testing.
    fn build_test_model() -> TrainableModel {
        ModelBuilder::new()
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 4,
                    output_dim: 8,
                },
                activation: Some(ActivationType::ReLU),
            })
            .add_layer(LayerDef {
                layer_type: LayerType::Dense {
                    input_dim: 8,
                    output_dim: 2,
                },
                activation: None,
            })
            .loss(LossFunction::MSE)
            .optimizer(OptimizerConfig::Adam {
                lr: 0.01,
                beta1: 0.9,
                beta2: 0.999,
                epsilon: 1e-8,
            })
            .build()
            .unwrap()
    }

    /// Helper to create a simple data loader for testing.
    fn build_test_loader() -> InMemoryDataLoader {
        let inputs = Tensor::new(
            vec![
                1.0, 2.0, 3.0, 4.0,
                5.0, 6.0, 7.0, 8.0,
                9.0, 10.0, 11.0, 12.0,
                13.0, 14.0, 15.0, 16.0,
                17.0, 18.0, 19.0, 20.0,
            ],
            vec![5, 4],
        ).unwrap();
        let targets = Tensor::new(
            vec![
                0.5, 1.0,
                1.5, 2.0,
                2.5, 3.0,
                3.5, 4.0,
                4.5, 5.0,
            ],
            vec![5, 2],
        ).unwrap();
        InMemoryDataLoader::new(inputs, targets, 2).unwrap()
    }

    #[test]
    fn test_epoch_report_fields() {
        let report = EpochReport {
            epoch: 3,
            train_loss: 0.25,
            val_loss: Some(0.30),
            learning_rate: 0.001,
        };
        assert_eq!(report.epoch, 3);
        assert_eq!(report.train_loss, 0.25);
        assert_eq!(report.val_loss, Some(0.30));
        assert_eq!(report.learning_rate, 0.001);
    }

    #[test]
    fn test_epoch_report_no_val_loss() {
        let report = EpochReport {
            epoch: 0,
            train_loss: 1.0,
            val_loss: None,
            learning_rate: 0.01,
        };
        assert_eq!(report.val_loss, None);
    }

    #[test]
    fn test_training_config_default() {
        let config = TrainingConfig::default();
        assert_eq!(config.epochs, 10);
        assert_eq!(config.validation_split, 0.2);
        assert_eq!(config.early_stopping_patience, None);
        assert_eq!(config.learning_rate_schedule, LrSchedule::Constant);
    }

    #[test]
    fn test_lr_schedule_constant() {
        let schedule = LrSchedule::Constant;
        assert_eq!(schedule.compute_lr(0.01, 0, 100), 0.01);
        assert_eq!(schedule.compute_lr(0.01, 50, 100), 0.01);
        assert_eq!(schedule.compute_lr(0.01, 100, 100), 0.01);
    }

    #[test]
    fn test_lr_schedule_step_decay() {
        let schedule = LrSchedule::StepDecay {
            step_size: 10,
            gamma: 0.5,
        };
        // Epoch 0-9: lr * 0.5^0 = 0.01
        assert_eq!(schedule.compute_lr(0.01, 0, 30), 0.01);
        assert_eq!(schedule.compute_lr(0.01, 9, 30), 0.01);
        // Epoch 10-19: lr * 0.5^1 = 0.005
        assert_eq!(schedule.compute_lr(0.01, 10, 30), 0.005);
        assert_eq!(schedule.compute_lr(0.01, 19, 30), 0.005);
        // Epoch 20-29: lr * 0.5^2 = 0.0025
        assert_eq!(schedule.compute_lr(0.01, 20, 30), 0.0025);
    }

    #[test]
    fn test_lr_schedule_cosine_annealing() {
        let schedule = LrSchedule::CosineAnnealing { min_lr: 0.0 };
        // At epoch 0: cos(0) = 1.0, factor = (1+1)/2 = 1.0, lr = 0.0 + (0.01 - 0.0) * 1.0 = 0.01
        let lr_0 = schedule.compute_lr(0.01, 0, 100);
        assert!((lr_0 - 0.01).abs() < 1e-6);

        // At epoch 50: cos(pi/2) ≈ 0, factor = (1+0)/2 = 0.5, lr = 0.0 + (0.01 - 0.0) * 0.5 = 0.005
        let lr_50 = schedule.compute_lr(0.01, 50, 100);
        assert!((lr_50 - 0.005).abs() < 1e-5);

        // At epoch 100: cos(pi) = -1, factor = (1-1)/2 = 0.0, lr = 0.0 + (0.01 - 0.0) * 0.0 = 0.0
        let lr_100 = schedule.compute_lr(0.01, 100, 100);
        assert!(lr_100.abs() < 1e-6);
    }

    #[test]
    fn test_lr_schedule_cosine_annealing_with_min_lr() {
        let schedule = LrSchedule::CosineAnnealing { min_lr: 0.001 };
        // At epoch 0: factor = 1.0, lr = 0.001 + (0.01 - 0.001) * 1.0 = 0.01
        let lr_0 = schedule.compute_lr(0.01, 0, 100);
        assert!((lr_0 - 0.01).abs() < 1e-6);

        // At epoch 100: factor = 0.0, lr = 0.001 + (0.01 - 0.001) * 0.0 = 0.001
        let lr_100 = schedule.compute_lr(0.01, 100, 100);
        assert!((lr_100 - 0.001).abs() < 1e-6);
    }

    #[test]
    fn test_lr_schedule_cosine_annealing_zero_total_epochs() {
        let schedule = LrSchedule::CosineAnnealing { min_lr: 0.0 };
        assert_eq!(schedule.compute_lr(0.01, 0, 0), 0.01);
        assert_eq!(schedule.compute_lr(0.01, 5, 0), 0.01);
    }

    #[test]
    fn test_training_session_new() {
        let model = build_test_model();
        let config = TrainingConfig::default();
        let session = TrainingSession::new(model.clone(), config.clone());

        assert_eq!(session.model.layers.len(), model.layers.len());
        assert_eq!(session.config.epochs, config.epochs);
        assert!(session.history.is_empty());
    }

    #[test]
    fn test_training_session_train_basic() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 5,
            validation_split: 0.0,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        session.train(&mut loader, None);

        // Should have 5 epoch reports
        assert_eq!(session.history.len(), 5);

        // Each report should have the correct epoch number
        for (i, report) in session.history.iter().enumerate() {
            assert_eq!(report.epoch, i);
        }

        // No validation loss when validation_split is 0
        for report in &session.history {
            assert_eq!(report.val_loss, None);
        }
    }

    #[test]
    fn test_training_session_train_with_validation() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 3,
            validation_split: 0.3,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        session.train(&mut loader, None);

        assert_eq!(session.history.len(), 3);

        // With validation_split > 0 and enough batches, we should have val_loss
        // (depends on batch count — with 5 samples and batch_size 2, we get 3 batches)
        // val_count = ceil(3 * 0.3) = 1, so 2 train batches, 1 val batch
        for report in &session.history {
            assert!(report.val_loss.is_some());
        }
    }

    #[test]
    fn test_training_session_progress_callback() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 3,
            validation_split: 0.0,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        use std::cell::Cell;
        use std::rc::Rc;
        let count = Rc::new(Cell::new(0usize));
        let count_clone = count.clone();
        let callback: Box<dyn FnMut(&EpochReport)> = Box::new(move |_report: &EpochReport| {
            count_clone.set(count_clone.get() + 1);
        });

        session.train(&mut loader, Some(callback));

        assert_eq!(count.get(), 3);
    }

    #[test]
    fn test_training_session_early_stopping() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 100, // high epoch count — should stop early
            validation_split: 0.3,
            early_stopping_patience: Some(3),
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        session.train(&mut loader, None);

        // Should have stopped before 100 epochs due to early stopping
        // (exact count depends on loss convergence behavior)
        assert!(session.history.len() < 100);
        assert!(!session.history.is_empty());
    }

    #[test]
    fn test_should_stop_early_no_patience() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 10,
            validation_split: 0.2,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::Constant,
        };
        let session = TrainingSession::new(model, config);
        assert!(!session.should_stop_early());
    }

    #[test]
    fn test_should_stop_early_no_history() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 10,
            validation_split: 0.2,
            early_stopping_patience: Some(3),
            learning_rate_schedule: LrSchedule::Constant,
        };
        let session = TrainingSession::new(model, config);
        assert!(!session.should_stop_early());
    }

    #[test]
    fn test_should_stop_early_improving() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 10,
            validation_split: 0.2,
            early_stopping_patience: Some(3),
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);

        // Decreasing validation loss — should NOT stop
        session.history.push(EpochReport {
            epoch: 0,
            train_loss: 1.0,
            val_loss: Some(1.0),
            learning_rate: 0.01,
        });
        session.history.push(EpochReport {
            epoch: 1,
            train_loss: 0.8,
            val_loss: Some(0.9),
            learning_rate: 0.01,
        });
        session.history.push(EpochReport {
            epoch: 2,
            train_loss: 0.6,
            val_loss: Some(0.8),
            learning_rate: 0.01,
        });
        session.history.push(EpochReport {
            epoch: 3,
            train_loss: 0.4,
            val_loss: Some(0.7),
            learning_rate: 0.01,
        });

        assert!(!session.should_stop_early());
    }

    #[test]
    fn test_should_stop_early_stagnating() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 10,
            validation_split: 0.2,
            early_stopping_patience: Some(3),
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);

        // Best loss at epoch 0, then stagnation for 3+ epochs
        session.history.push(EpochReport {
            epoch: 0,
            train_loss: 1.0,
            val_loss: Some(0.5),
            learning_rate: 0.01,
        });
        session.history.push(EpochReport {
            epoch: 1,
            train_loss: 0.9,
            val_loss: Some(0.6),
            learning_rate: 0.01,
        });
        session.history.push(EpochReport {
            epoch: 2,
            train_loss: 0.8,
            val_loss: Some(0.7),
            learning_rate: 0.01,
        });
        session.history.push(EpochReport {
            epoch: 3,
            train_loss: 0.7,
            val_loss: Some(0.8),
            learning_rate: 0.01,
        });

        assert!(session.should_stop_early());
    }

    #[test]
    fn test_export_onnx_success() {
        let model = build_test_model();
        let config = TrainingConfig::default();
        let mut session = TrainingSession::new(model, config);

        // Add some history
        session.history.push(EpochReport {
            epoch: 0,
            train_loss: 0.5,
            val_loss: Some(0.6),
            learning_rate: 0.01,
        });

        let temp_dir = std::env::temp_dir();
        let path = temp_dir.join("test_export_onnx.json");

        let result = session.export_onnx(&path);
        assert!(result.is_ok());

        // Verify file was written and contains expected metadata
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("phi-ml-onnx-stub"));
        assert!(content.contains("\"version\": \"0.1.0\""));
        assert!(content.contains("\"num_layers\": 2"));
        assert!(content.contains("\"epochs_trained\": 1"));

        // Cleanup
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_export_onnx_invalid_path() {
        let model = build_test_model();
        let config = TrainingConfig::default();
        let session = TrainingSession::new(model, config);

        // Try to write to a non-existent directory
        let path = Path::new("/nonexistent_dir_xyz/model.json");
        let result = session.export_onnx(path);
        assert!(result.is_err());
        if let Err(PhiMlError::Io { operation, .. }) = result {
            assert_eq!(operation, "export_onnx");
        }
    }

    #[test]
    fn test_training_loss_decreases() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 10,
            validation_split: 0.0,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::Constant,
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        session.train(&mut loader, None);

        // Training loss should generally decrease over epochs
        // (with our stub gradient update, parameters move toward targets)
        let first_loss = session.history.first().unwrap().train_loss;
        let last_loss = session.history.last().unwrap().train_loss;
        assert!(
            last_loss <= first_loss,
            "Expected loss to decrease: first={}, last={}",
            first_loss,
            last_loss
        );
    }

    #[test]
    fn test_training_with_step_decay_schedule() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 6,
            validation_split: 0.0,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::StepDecay {
                step_size: 3,
                gamma: 0.5,
            },
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        session.train(&mut loader, None);

        assert_eq!(session.history.len(), 6);

        // First 3 epochs should have base LR
        for i in 0..3 {
            assert!((session.history[i].learning_rate - 0.01).abs() < 1e-6);
        }
        // Next 3 epochs should have LR * 0.5
        for i in 3..6 {
            assert!((session.history[i].learning_rate - 0.005).abs() < 1e-6);
        }
    }

    #[test]
    fn test_training_with_cosine_annealing_schedule() {
        let model = build_test_model();
        let config = TrainingConfig {
            epochs: 5,
            validation_split: 0.0,
            early_stopping_patience: None,
            learning_rate_schedule: LrSchedule::CosineAnnealing { min_lr: 0.0 },
        };
        let mut session = TrainingSession::new(model, config);
        let mut loader = build_test_loader();

        session.train(&mut loader, None);

        assert_eq!(session.history.len(), 5);

        // Learning rate should decrease over epochs with cosine annealing
        for i in 1..session.history.len() {
            assert!(
                session.history[i].learning_rate <= session.history[i - 1].learning_rate + 1e-6,
                "LR should decrease: epoch {} lr={}, epoch {} lr={}",
                i - 1,
                session.history[i - 1].learning_rate,
                i,
                session.history[i].learning_rate,
            );
        }
    }

    #[test]
    fn test_split_batches_no_validation() {
        let batches = vec![
            Batch {
                inputs: Tensor::new(vec![1.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![0.0], vec![1, 1]).unwrap(),
            },
            Batch {
                inputs: Tensor::new(vec![2.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![1.0], vec![1, 1]).unwrap(),
            },
        ];

        let (train, val) = TrainingSession::split_batches(&batches, 0.0);
        assert_eq!(train.len(), 2);
        assert_eq!(val.len(), 0);
    }

    #[test]
    fn test_split_batches_with_validation() {
        let batches = vec![
            Batch {
                inputs: Tensor::new(vec![1.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![0.0], vec![1, 1]).unwrap(),
            },
            Batch {
                inputs: Tensor::new(vec![2.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![1.0], vec![1, 1]).unwrap(),
            },
            Batch {
                inputs: Tensor::new(vec![3.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![0.0], vec![1, 1]).unwrap(),
            },
            Batch {
                inputs: Tensor::new(vec![4.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![1.0], vec![1, 1]).unwrap(),
            },
            Batch {
                inputs: Tensor::new(vec![5.0], vec![1, 1]).unwrap(),
                targets: Tensor::new(vec![0.0], vec![1, 1]).unwrap(),
            },
        ];

        let (train, val) = TrainingSession::split_batches(&batches, 0.2);
        // ceil(5 * 0.2) = 1 val batch, 4 train batches
        assert_eq!(train.len(), 4);
        assert_eq!(val.len(), 1);
    }

    #[test]
    fn test_split_batches_empty() {
        let batches: Vec<Batch> = vec![];
        let (train, val) = TrainingSession::split_batches(&batches, 0.2);
        assert_eq!(train.len(), 0);
        assert_eq!(val.len(), 0);
    }
}
