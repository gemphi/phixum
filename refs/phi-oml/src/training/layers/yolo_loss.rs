//! MLCompute YOLO loss layer for object detection training.
//!
//! Implements the YOLO (You Only Look Once) detection loss combining:
//! - Coordinate loss (MSE on bounding box center and size predictions)
//! - Objectness loss (BCE for cells containing objects)
//! - No-objectness loss (BCE for cells without objects)
//! - Classification loss (cross-entropy on class probabilities)
//!
//! Each component is weighted by configurable lambda values.

use crate::error::PhiMlError;
use crate::training::tensor::check_nan_inf;

/// Configuration for the YOLO loss layer.
///
/// Controls the relative weighting of each loss component and the
/// detection grid parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct MLCYOLOLossConfig {
    /// Weight for coordinate (bounding box) loss. Default: 5.0.
    pub lambda_coord: f64,
    /// Weight for objectness loss (cells with objects). Default: 1.0.
    pub lambda_obj: f64,
    /// Weight for no-objectness loss (cells without objects). Default: 0.5.
    pub lambda_noobj: f64,
    /// Weight for classification loss. Default: 1.0.
    pub lambda_class: f64,
    /// Number of object classes.
    pub num_classes: usize,
    /// Number of anchor boxes per grid cell.
    pub num_anchors: usize,
}

impl Default for MLCYOLOLossConfig {
    fn default() -> Self {
        Self {
            lambda_coord: 5.0,
            lambda_obj: 1.0,
            lambda_noobj: 0.5,
            lambda_class: 1.0,
            num_classes: 20,
            num_anchors: 5,
        }
    }
}

/// YOLO detection loss layer.
///
/// Computes the combined YOLO loss from prediction and target tensors.
///
/// ## Input Format
///
/// Both predictions and targets are flat `f64` slices representing tensors of shape:
/// `[batch, grid_h, grid_w, num_anchors * (5 + num_classes)]`
///
/// For each anchor, the 5 + num_classes values are laid out as:
/// `[tx, ty, tw, th, objectness, class_0, class_1, ..., class_N]`
///
/// where:
/// - `tx, ty` — predicted center offsets
/// - `tw, th` — predicted width/height (log-space)
/// - `objectness` — confidence that an object exists (0.0 or 1.0 in targets)
/// - `class_i` — class probability (one-hot in targets)
#[derive(Debug, Clone)]
pub struct MLCYOLOLossLayer {
    config: MLCYOLOLossConfig,
}

impl MLCYOLOLossLayer {
    /// Create a new YOLO loss layer with the given configuration.
    pub fn new(config: MLCYOLOLossConfig) -> Self {
        Self { config }
    }

    /// Returns the expected number of values per anchor box.
    ///
    /// This is `5 + num_classes` where 5 = (tx, ty, tw, th, objectness).
    #[inline]
    pub fn values_per_anchor(&self) -> usize {
        5 + self.config.num_classes
    }

    /// Returns a reference to the layer configuration.
    pub fn config(&self) -> &MLCYOLOLossConfig {
        &self.config
    }

    /// Compute the YOLO detection loss (forward pass).
    ///
    /// # Arguments
    /// * `predictions` - Flat f64 slice of predicted values
    /// * `targets` - Flat f64 slice of target values
    /// * `shape` - Tensor shape as `(batch, grid_h, grid_w)`
    ///
    /// # Returns
    /// A single-element `Vec<f64>` containing the total weighted loss.
    ///
    /// # Errors
    /// Returns `PhiMlError::ShapeMismatch` if predictions and targets have
    /// different lengths or don't match the expected shape.
    pub fn forward(
        &self,
        predictions: &[f64],
        targets: &[f64],
        shape: (usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, grid_h, grid_w) = shape;
        let anchor_size = self.values_per_anchor();
        let cell_size = self.config.num_anchors * anchor_size;
        let expected_len = batch * grid_h * grid_w * cell_size;

        // Validate prediction shape
        if predictions.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCYOLOLossLayer::forward".to_string(),
                message: format!(
                    "Predictions length {} doesn't match expected shape \
                     [batch={}, grid_h={}, grid_w={}, anchors={}, values_per_anchor={}] \
                     (expected {})",
                    predictions.len(),
                    batch, grid_h, grid_w,
                    self.config.num_anchors, anchor_size,
                    expected_len
                ),
            });
        }

        // Validate target shape
        if targets.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCYOLOLossLayer::forward".to_string(),
                message: format!(
                    "Targets length {} doesn't match expected shape \
                     [batch={}, grid_h={}, grid_w={}, anchors={}, values_per_anchor={}] \
                     (expected {})",
                    targets.len(),
                    batch, grid_h, grid_w,
                    self.config.num_anchors, anchor_size,
                    expected_len
                ),
            });
        }

        // Validate prediction/target shape match
        if predictions.len() != targets.len() {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCYOLOLossLayer::forward".to_string(),
                message: format!(
                    "Predictions length {} doesn't match targets length {}",
                    predictions.len(),
                    targets.len()
                ),
            });
        }

        let mut coord_loss = 0.0f64;
        let mut obj_loss = 0.0f64;
        let mut noobj_loss = 0.0f64;
        let mut class_loss = 0.0f64;

        // Iterate over all cells and anchors
        for b in 0..batch {
            for gy in 0..grid_h {
                for gx in 0..grid_w {
                    for a in 0..self.config.num_anchors {
                        let base_idx = ((b * grid_h + gy) * grid_w + gx)
                            * cell_size
                            + a * anchor_size;

                        // Extract prediction components
                        let pred_tx = predictions[base_idx];
                        let pred_ty = predictions[base_idx + 1];
                        let pred_tw = predictions[base_idx + 2];
                        let pred_th = predictions[base_idx + 3];
                        let pred_obj = predictions[base_idx + 4];

                        // Extract target components
                        let target_tx = targets[base_idx];
                        let target_ty = targets[base_idx + 1];
                        let target_tw = targets[base_idx + 2];
                        let target_th = targets[base_idx + 3];
                        let target_obj = targets[base_idx + 4];

                        let has_object = target_obj > 0.5;

                        if has_object {
                            // Coordinate loss: MSE on (tx, ty, tw, th)
                            coord_loss += (pred_tx - target_tx).powi(2)
                                + (pred_ty - target_ty).powi(2)
                                + (pred_tw - target_tw).powi(2)
                                + (pred_th - target_th).powi(2);

                            // Objectness loss: BCE for cells with objects
                            obj_loss += bce(pred_obj, target_obj);

                            // Classification loss: cross-entropy
                            for c in 0..self.config.num_classes {
                                let pred_class = predictions[base_idx + 5 + c];
                                let target_class = targets[base_idx + 5 + c];
                                class_loss += bce(pred_class, target_class);
                            }
                        } else {
                            // No-objectness loss: BCE for cells without objects
                            noobj_loss += bce(pred_obj, target_obj);
                        }
                    }
                }
            }
        }

        // Apply lambda weights
        let total_loss = self.config.lambda_coord * coord_loss
            + self.config.lambda_obj * obj_loss
            + self.config.lambda_noobj * noobj_loss
            + self.config.lambda_class * class_loss;

        // Check for NaN/Inf
        let output_f32 = vec![total_loss as f32];
        check_nan_inf(&output_f32, "MLCYOLOLossLayer::forward")?;

        Ok(vec![total_loss])
    }

    /// Compute gradients of the YOLO loss with respect to predictions (backward pass).
    ///
    /// # Arguments
    /// * `predictions` - Flat f64 slice of predicted values (from forward pass)
    /// * `targets` - Flat f64 slice of target values
    /// * `shape` - Tensor shape as `(batch, grid_h, grid_w)`
    ///
    /// # Returns
    /// A `Vec<f64>` of the same length as predictions containing the gradient
    /// of the loss with respect to each prediction element.
    ///
    /// # Errors
    /// Returns `PhiMlError::ShapeMismatch` if predictions and targets have
    /// different lengths or don't match the expected shape.
    pub fn backward(
        &self,
        predictions: &[f64],
        targets: &[f64],
        shape: (usize, usize, usize),
    ) -> Result<Vec<f64>, PhiMlError> {
        let (batch, grid_h, grid_w) = shape;
        let anchor_size = self.values_per_anchor();
        let cell_size = self.config.num_anchors * anchor_size;
        let expected_len = batch * grid_h * grid_w * cell_size;

        if predictions.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCYOLOLossLayer::backward".to_string(),
                message: format!(
                    "Predictions length {} doesn't match expected shape (expected {})",
                    predictions.len(), expected_len
                ),
            });
        }

        if targets.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCYOLOLossLayer::backward".to_string(),
                message: format!(
                    "Targets length {} doesn't match expected shape (expected {})",
                    targets.len(), expected_len
                ),
            });
        }

        let mut grad = vec![0.0f64; expected_len];

        for b in 0..batch {
            for gy in 0..grid_h {
                for gx in 0..grid_w {
                    for a in 0..self.config.num_anchors {
                        let base_idx = ((b * grid_h + gy) * grid_w + gx)
                            * cell_size
                            + a * anchor_size;

                        let pred_tx = predictions[base_idx];
                        let pred_ty = predictions[base_idx + 1];
                        let pred_tw = predictions[base_idx + 2];
                        let pred_th = predictions[base_idx + 3];
                        let pred_obj = predictions[base_idx + 4];

                        let target_tx = targets[base_idx];
                        let target_ty = targets[base_idx + 1];
                        let target_tw = targets[base_idx + 2];
                        let target_th = targets[base_idx + 3];
                        let target_obj = targets[base_idx + 4];

                        let has_object = target_obj > 0.5;

                        if has_object {
                            // Gradient of MSE coord loss: 2 * (pred - target)
                            grad[base_idx] =
                                self.config.lambda_coord * 2.0 * (pred_tx - target_tx);
                            grad[base_idx + 1] =
                                self.config.lambda_coord * 2.0 * (pred_ty - target_ty);
                            grad[base_idx + 2] =
                                self.config.lambda_coord * 2.0 * (pred_tw - target_tw);
                            grad[base_idx + 3] =
                                self.config.lambda_coord * 2.0 * (pred_th - target_th);

                            // Gradient of BCE obj loss
                            grad[base_idx + 4] =
                                self.config.lambda_obj * bce_grad(pred_obj, target_obj);

                            // Gradient of BCE class loss
                            for c in 0..self.config.num_classes {
                                let pred_class = predictions[base_idx + 5 + c];
                                let target_class = targets[base_idx + 5 + c];
                                grad[base_idx + 5 + c] = self.config.lambda_class
                                    * bce_grad(pred_class, target_class);
                            }
                        } else {
                            // Gradient of BCE noobj loss
                            grad[base_idx + 4] =
                                self.config.lambda_noobj * bce_grad(pred_obj, target_obj);
                        }
                    }
                }
            }
        }

        Ok(grad)
    }
}

/// Binary cross-entropy loss for a single prediction/target pair.
///
/// BCE = -(target * ln(pred) + (1 - target) * ln(1 - pred))
///
/// Clamps `pred` to `[epsilon, 1 - epsilon]` for numerical stability.
#[inline]
fn bce(pred: f64, target: f64) -> f64 {
    let eps = 1e-7;
    let p = pred.clamp(eps, 1.0 - eps);
    -(target * p.ln() + (1.0 - target) * (1.0 - p).ln())
}

/// Gradient of binary cross-entropy with respect to prediction.
///
/// d(BCE)/d(pred) = -(target / pred) + (1 - target) / (1 - pred)
///                = (pred - target) / (pred * (1 - pred))
///
/// Clamps `pred` to `[epsilon, 1 - epsilon]` for numerical stability.
#[inline]
fn bce_grad(pred: f64, target: f64) -> f64 {
    let eps = 1e-7;
    let p = pred.clamp(eps, 1.0 - eps);
    (p - target) / (p * (1.0 - p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_config(num_classes: usize, num_anchors: usize) -> MLCYOLOLossConfig {
        MLCYOLOLossConfig {
            num_classes,
            num_anchors,
            ..Default::default()
        }
    }

    #[test]
    fn test_default_config() {
        let config = MLCYOLOLossConfig::default();
        assert_eq!(config.lambda_coord, 5.0);
        assert_eq!(config.lambda_obj, 1.0);
        assert_eq!(config.lambda_noobj, 0.5);
        assert_eq!(config.lambda_class, 1.0);
        assert_eq!(config.num_classes, 20);
        assert_eq!(config.num_anchors, 5);
    }

    #[test]
    fn test_values_per_anchor() {
        let layer = MLCYOLOLossLayer::new(make_config(3, 2));
        assert_eq!(layer.values_per_anchor(), 8); // 5 + 3
    }

    #[test]
    fn test_shape_mismatch_predictions_too_short() {
        let layer = MLCYOLOLossLayer::new(make_config(2, 1));
        // shape (1, 2, 2) with 1 anchor and 7 values per anchor = 28 elements
        let predictions = vec![0.0; 10]; // wrong
        let targets = vec![0.0; 28];
        let result = layer.forward(&predictions, &targets, (1, 2, 2));
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Predictions length"));
    }

    #[test]
    fn test_shape_mismatch_targets_too_short() {
        let layer = MLCYOLOLossLayer::new(make_config(2, 1));
        let predictions = vec![0.0; 28];
        let targets = vec![0.0; 10]; // wrong
        let result = layer.forward(&predictions, &targets, (1, 2, 2));
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Targets length"));
    }

    #[test]
    fn test_zero_loss_when_predictions_equal_targets() {
        let layer = MLCYOLOLossLayer::new(make_config(2, 1));
        // 1 batch, 1x1 grid, 1 anchor, 7 values per anchor
        // target has object: objectness = 1.0, class one-hot [1, 0]
        let anchor_size = 7;

        // When predictions == targets exactly (with obj=1.0 and class=[1,0])
        let mut targets = vec![0.0f64; anchor_size];
        targets[0] = 0.3;
        targets[1] = 0.4;
        targets[2] = 0.1;
        targets[3] = 0.2;
        targets[4] = 1.0; // has object
        targets[5] = 1.0; // class 0
        targets[6] = 0.0; // class 1

        // Predictions match targets for coords, but obj/class use BCE
        let preds = targets.clone();
        // Set predictions to match targets exactly for coords
        // For BCE components, perfect match means pred=target
        // BCE(1.0, 1.0) = -ln(1.0) = 0, BCE(0.0, 0.0) = -ln(1.0) = 0
        // But we clamp, so it's approximately 0
        let result = layer.forward(&preds, &targets, (1, 1, 1)).unwrap();
        // Coord loss = 0 (exact match), BCE losses ≈ 0 (clamped)
        assert!(result[0] < 1e-5);
    }

    #[test]
    fn test_noobj_loss_only_when_no_object() {
        let layer = MLCYOLOLossLayer::new(MLCYOLOLossConfig {
            lambda_coord: 5.0,
            lambda_obj: 1.0,
            lambda_noobj: 0.5,
            lambda_class: 1.0,
            num_classes: 2,
            num_anchors: 1,
        });
        // Target: no object (objectness = 0.0)
        let anchor_size = 7;
        let mut targets = vec![0.0f64; anchor_size];
        targets[4] = 0.0; // no object

        // Prediction: objectness = 0.5 (wrong)
        let mut predictions = vec![0.0f64; anchor_size];
        predictions[4] = 0.5;

        let result = layer.forward(&predictions, &targets, (1, 1, 1)).unwrap();
        // Only noobj_loss should contribute
        // BCE(0.5, 0.0) = -(0 * ln(0.5) + 1 * ln(0.5)) = -ln(0.5) = ln(2)
        let expected_noobj = 0.5 * (-(0.5f64.ln())); // lambda_noobj * BCE
        assert!((result[0] - expected_noobj).abs() < 1e-6);
    }

    #[test]
    fn test_coord_loss_contributes_with_object() {
        let layer = MLCYOLOLossLayer::new(MLCYOLOLossConfig {
            lambda_coord: 5.0,
            lambda_obj: 0.0,    // disable obj loss for isolation
            lambda_noobj: 0.0,  // disable noobj loss
            lambda_class: 0.0,  // disable class loss
            num_classes: 1,
            num_anchors: 1,
        });
        let anchor_size = 6; // 5 + 1 class
        let mut targets = vec![0.0f64; anchor_size];
        targets[4] = 1.0; // has object

        let mut predictions = vec![0.0f64; anchor_size];
        predictions[0] = 1.0; // tx off by 1.0
        predictions[4] = 0.5; // objectness (doesn't matter, lambda=0)

        let result = layer.forward(&predictions, &targets, (1, 1, 1)).unwrap();
        // coord_loss = (1-0)^2 + 0 + 0 + 0 = 1.0
        // total = 5.0 * 1.0 = 5.0
        assert!((result[0] - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_backward_shape_mismatch() {
        let layer = MLCYOLOLossLayer::new(make_config(2, 1));
        let predictions = vec![0.0; 10]; // wrong length
        let targets = vec![0.0; 28];
        let result = layer.backward(&predictions, &targets, (1, 2, 2));
        assert!(result.is_err());
    }

    #[test]
    fn test_backward_gradient_length() {
        let layer = MLCYOLOLossLayer::new(make_config(2, 1));
        let anchor_size = 7;
        let len = 1 * 2 * 2 * anchor_size; // batch=1, grid=2x2
        let predictions = vec![0.5f64; len];
        let mut targets = vec![0.0f64; len];
        // Set some cells to have objects
        targets[4] = 1.0;
        targets[5] = 1.0;

        let grad = layer.backward(&predictions, &targets, (1, 2, 2)).unwrap();
        assert_eq!(grad.len(), len);
    }

    #[test]
    fn test_backward_zero_grad_for_noobj_coords() {
        let layer = MLCYOLOLossLayer::new(make_config(1, 1));
        let anchor_size = 6;
        // No object in target
        let targets = vec![0.0f64; anchor_size];
        let predictions = vec![0.5f64; anchor_size];

        let grad = layer.backward(&predictions, &targets, (1, 1, 1)).unwrap();
        // Coord gradients should be zero when no object
        assert_eq!(grad[0], 0.0); // tx
        assert_eq!(grad[1], 0.0); // ty
        assert_eq!(grad[2], 0.0); // tw
        assert_eq!(grad[3], 0.0); // th
        // Class gradients should be zero when no object
        assert_eq!(grad[5], 0.0); // class 0
        // Only objectness gradient should be non-zero
        assert!(grad[4] != 0.0);
    }

    #[test]
    fn test_multi_anchor_forward() {
        let layer = MLCYOLOLossLayer::new(MLCYOLOLossConfig {
            lambda_coord: 1.0,
            lambda_obj: 0.0,
            lambda_noobj: 0.0,
            lambda_class: 0.0,
            num_classes: 1,
            num_anchors: 2,
        });
        let anchor_size = 6; // 5 + 1
        let cell_size = 2 * anchor_size; // 2 anchors
        // 1 batch, 1x1 grid
        let mut targets = vec![0.0f64; cell_size];
        targets[4] = 1.0; // anchor 0 has object
        targets[anchor_size + 4] = 1.0; // anchor 1 has object

        let mut predictions = vec![0.0f64; cell_size];
        predictions[0] = 1.0; // anchor 0: tx off by 1
        predictions[4] = 0.5;
        predictions[anchor_size] = 2.0; // anchor 1: tx off by 2
        predictions[anchor_size + 4] = 0.5;

        let result = layer.forward(&predictions, &targets, (1, 1, 1)).unwrap();
        // coord_loss = 1^2 + 2^2 = 5.0, total = 1.0 * 5.0 = 5.0
        assert!((result[0] - 5.0).abs() < 1e-10);
    }
}
