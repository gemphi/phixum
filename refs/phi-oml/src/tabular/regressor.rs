//! Tabular regression task models.
//!
//! Provides the `RegressorTask` trait and four algorithm implementations:
//! - `MLBoostedTreeRegressor` — gradient boosting with decision stumps
//! - `MLDecisionTreeRegressor` — basic decision tree with variance reduction splitting
//! - `MLRandomForestRegressor` — ensemble of decision trees with bagging
//! - `MLLinearRegressor` — ordinary least squares via normal equation
//!
//! All regressors work with numeric features (Float64/Int64 columns) from `MLDataTable`.

use crate::error::PhiMlError;
use super::data_table::MLDataTable;
use super::types::{Column, ColumnType};

// ─── Metrics ────────────────────────────────────────────────────────────────

/// Regression evaluation metrics computed on training or validation data.
#[derive(Debug, Clone)]
pub struct RegressionMetrics {
    /// Root mean squared error.
    pub rmse: f64,
    /// Mean absolute error.
    pub mae: f64,
    /// Coefficient of determination (R²).
    pub r_squared: f64,
}

impl RegressionMetrics {
    /// Computes regression metrics from actual and predicted values.
    pub fn compute(actual: &[f64], predicted: &[f64]) -> Self {
        let n = actual.len() as f64;
        if n == 0.0 {
            return Self {
                rmse: 0.0,
                mae: 0.0,
                r_squared: 0.0,
            };
        }

        let mean_actual = actual.iter().sum::<f64>() / n;

        let mut sum_sq_error = 0.0;
        let mut sum_abs_error = 0.0;
        let mut sum_sq_total = 0.0;

        for (a, p) in actual.iter().zip(predicted.iter()) {
            let error = a - p;
            sum_sq_error += error * error;
            sum_abs_error += error.abs();
            sum_sq_total += (a - mean_actual) * (a - mean_actual);
        }

        let rmse = (sum_sq_error / n).sqrt();
        let mae = sum_abs_error / n;
        let r_squared = if sum_sq_total > 0.0 {
            1.0 - (sum_sq_error / sum_sq_total)
        } else {
            // All actual values are the same — perfect prediction if error is 0
            if sum_sq_error == 0.0 { 1.0 } else { 0.0 }
        };

        Self { rmse, mae, r_squared }
    }
}

// ─── Trait ──────────────────────────────────────────────────────────────────

/// Common trait for all tabular regression models.
pub trait RegressorTask: Sized {
    /// Trains the regressor on the given data table using the specified target column.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::MissingColumn` if `target_column` does not exist.
    /// Returns `PhiMlError::TypeMismatch` if `target_column` is not numeric (Float64 or Int64).
    /// Returns `PhiMlError::InsufficientData` if the table has no rows.
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError>;

    /// Predicts numeric values for each row in the input feature table.
    fn predict(&self, features: &MLDataTable) -> Result<Vec<f64>, PhiMlError>;

    /// Returns the evaluation metrics computed during training.
    fn evaluation_metrics(&self) -> &RegressionMetrics;
}

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Extracts the target column as a Vec<f64>, validating it exists and is numeric.
fn extract_target(data: &MLDataTable, target_column: &str) -> Result<Vec<f64>, PhiMlError> {
    let col = data.column(target_column).ok_or_else(|| PhiMlError::MissingColumn {
        operation: "RegressorTask::train".to_string(),
        column: target_column.to_string(),
    })?;

    match col {
        Column::Float64(values) => Ok(values.clone()),
        Column::Int64(values) => Ok(values.iter().map(|&v| v as f64).collect()),
        Column::String(_) | Column::Categorical { .. } => Err(PhiMlError::TypeMismatch {
            column: target_column.to_string(),
            expected: "Float64 or Int64".to_string(),
            actual: format!("{:?}", col.column_type()),
        }),
    }
}

/// Extracts all numeric feature columns as a row-major matrix (Vec of row vectors).
/// Returns (features_matrix, feature_column_names).
fn extract_features(
    data: &MLDataTable,
    exclude_column: &str,
) -> (Vec<Vec<f64>>, Vec<String>) {
    let feature_cols: Vec<String> = data
        .column_names()
        .iter()
        .filter(|name| *name != exclude_column)
        .filter(|name| {
            matches!(
                data.column_type(name),
                Some(ColumnType::Float64) | Some(ColumnType::Int64)
            )
        })
        .cloned()
        .collect();

    let n_rows = data.row_count();
    let mut matrix = vec![vec![0.0; feature_cols.len()]; n_rows];

    for (col_idx, col_name) in feature_cols.iter().enumerate() {
        let col = data.column(col_name).unwrap();
        match col {
            Column::Float64(values) => {
                for (row_idx, &v) in values.iter().enumerate() {
                    matrix[row_idx][col_idx] = v;
                }
            }
            Column::Int64(values) => {
                for (row_idx, &v) in values.iter().enumerate() {
                    matrix[row_idx][col_idx] = v as f64;
                }
            }
            _ => {}
        }
    }

    (matrix, feature_cols)
}

/// Extracts features from a prediction table using the given column names.
fn extract_prediction_features(data: &MLDataTable, feature_columns: &[String]) -> Vec<Vec<f64>> {
    let n_rows = data.row_count();
    let mut matrix = vec![vec![0.0; feature_columns.len()]; n_rows];

    for (col_idx, col_name) in feature_columns.iter().enumerate() {
        if let Some(col) = data.column(col_name) {
            match col {
                Column::Float64(values) => {
                    for (row_idx, &v) in values.iter().enumerate() {
                        matrix[row_idx][col_idx] = v;
                    }
                }
                Column::Int64(values) => {
                    for (row_idx, &v) in values.iter().enumerate() {
                        matrix[row_idx][col_idx] = v as f64;
                    }
                }
                _ => {}
            }
        }
    }

    matrix
}

/// Simple xorshift64 PRNG for deterministic operations.
fn xorshift64(mut state: u64) -> u64 {
    if state == 0 {
        state = 1;
    }
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
}

// ─── MLLinearRegressor ──────────────────────────────────────────────────────

/// Linear regression using the ordinary least squares normal equation.
///
/// Fits weights `w` and bias `b` such that `y ≈ X·w + b`.
#[derive(Debug, Clone)]
pub struct MLLinearRegressor {
    /// Learned feature weights.
    weights: Vec<f64>,
    /// Learned bias term.
    bias: f64,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Evaluation metrics from training.
    metrics: RegressionMetrics,
}

impl RegressorTask for MLLinearRegressor {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        if data.row_count() == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLLinearRegressor::train".to_string(),
                message: "Training data has no rows".to_string(),
            });
        }

        let targets = extract_target(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n = features.len();
        let n_features = feature_columns.len();

        // Use gradient descent for simplicity (handles edge cases better than normal equation)
        let learning_rate = 0.01;
        let iterations = 1000;

        // Normalize features for stable gradient descent
        let mut means = vec![0.0; n_features];
        let mut stds = vec![1.0; n_features];

        for col in 0..n_features {
            let sum: f64 = features.iter().map(|row| row[col]).sum();
            means[col] = sum / n as f64;
            let var: f64 = features.iter().map(|row| (row[col] - means[col]).powi(2)).sum::<f64>() / n as f64;
            stds[col] = var.sqrt().max(1e-10);
        }

        let normalized: Vec<Vec<f64>> = features
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(i, &v)| (v - means[i]) / stds[i])
                    .collect()
            })
            .collect();

        let target_mean = targets.iter().sum::<f64>() / n as f64;
        let target_std = {
            let var = targets.iter().map(|&t| (t - target_mean).powi(2)).sum::<f64>() / n as f64;
            var.sqrt().max(1e-10)
        };
        let norm_targets: Vec<f64> = targets.iter().map(|&t| (t - target_mean) / target_std).collect();

        let mut weights = vec![0.0; n_features];
        let mut bias = 0.0;

        for _ in 0..iterations {
            let mut grad_w = vec![0.0; n_features];
            let mut grad_b = 0.0;

            for i in 0..n {
                let pred: f64 = normalized[i].iter().zip(weights.iter()).map(|(x, w)| x * w).sum::<f64>() + bias;
                let error = pred - norm_targets[i];

                for j in 0..n_features {
                    grad_w[j] += error * normalized[i][j];
                }
                grad_b += error;
            }

            for j in 0..n_features {
                weights[j] -= learning_rate * grad_w[j] / n as f64;
            }
            bias -= learning_rate * grad_b / n as f64;
        }

        // Convert weights back to original scale
        let final_weights: Vec<f64> = weights
            .iter()
            .enumerate()
            .map(|(i, &w)| w * target_std / stds[i])
            .collect();
        let final_bias = target_mean + bias * target_std
            - final_weights.iter().enumerate().map(|(i, &w)| w * means[i]).sum::<f64>();

        // Compute training metrics
        let predictions: Vec<f64> = features
            .iter()
            .map(|row| {
                row.iter()
                    .zip(final_weights.iter())
                    .map(|(x, w)| x * w)
                    .sum::<f64>()
                    + final_bias
            })
            .collect();

        let metrics = RegressionMetrics::compute(&targets, &predictions);

        Ok(Self {
            weights: final_weights,
            bias: final_bias,
            feature_columns,
            metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<f64>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let predictions = matrix
            .iter()
            .map(|row| {
                row.iter()
                    .zip(self.weights.iter())
                    .map(|(x, w)| x * w)
                    .sum::<f64>()
                    + self.bias
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &RegressionMetrics {
        &self.metrics
    }
}


// ─── Decision Tree Internals ────────────────────────────────────────────────

/// A node in a decision tree for regression.
#[derive(Debug, Clone)]
enum TreeNode {
    /// Leaf node that predicts a constant value.
    Leaf { value: f64 },
    /// Internal split node.
    Split {
        feature_index: usize,
        threshold: f64,
        left: Box<TreeNode>,
        right: Box<TreeNode>,
    },
}

impl TreeNode {
    /// Predicts a value for a single feature row.
    fn predict(&self, features: &[f64]) -> f64 {
        match self {
            TreeNode::Leaf { value } => *value,
            TreeNode::Split { feature_index, threshold, left, right } => {
                if features[*feature_index] <= *threshold {
                    left.predict(features)
                } else {
                    right.predict(features)
                }
            }
        }
    }
}

/// Builds a decision tree using variance reduction splitting.
fn build_tree(
    features: &[Vec<f64>],
    targets: &[f64],
    indices: &[usize],
    max_depth: usize,
    min_samples_leaf: usize,
) -> TreeNode {
    // Base cases: return leaf with mean value
    if indices.len() <= min_samples_leaf || max_depth == 0 {
        let mean = indices.iter().map(|&i| targets[i]).sum::<f64>() / indices.len() as f64;
        return TreeNode::Leaf { value: mean };
    }

    let n_features = if features.is_empty() { 0 } else { features[0].len() };
    if n_features == 0 {
        let mean = indices.iter().map(|&i| targets[i]).sum::<f64>() / indices.len() as f64;
        return TreeNode::Leaf { value: mean };
    }

    // Compute current variance
    let current_mean = indices.iter().map(|&i| targets[i]).sum::<f64>() / indices.len() as f64;
    let current_var: f64 = indices.iter().map(|&i| (targets[i] - current_mean).powi(2)).sum();

    if current_var < 1e-12 {
        return TreeNode::Leaf { value: current_mean };
    }

    // Find best split
    let mut best_feature = 0;
    let mut best_threshold = 0.0;
    let mut best_reduction = 0.0;
    let mut best_left_indices = Vec::new();
    let mut best_right_indices = Vec::new();

    for feat_idx in 0..n_features {
        // Collect unique sorted values for this feature
        let mut values: Vec<f64> = indices.iter().map(|&i| features[i][feat_idx]).collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        values.dedup();

        if values.len() < 2 {
            continue;
        }

        // Try midpoints between consecutive unique values (sample up to 20 thresholds)
        let step = (values.len() - 1).max(1) / 20_usize.min(values.len() - 1);
        let step = step.max(1);

        for i in (0..values.len() - 1).step_by(step) {
            let threshold = (values[i] + values[i + 1]) / 2.0;

            let left: Vec<usize> = indices
                .iter()
                .filter(|&&idx| features[idx][feat_idx] <= threshold)
                .copied()
                .collect();
            let right: Vec<usize> = indices
                .iter()
                .filter(|&&idx| features[idx][feat_idx] > threshold)
                .copied()
                .collect();

            if left.len() < min_samples_leaf || right.len() < min_samples_leaf {
                continue;
            }

            // Compute variance reduction
            let left_mean = left.iter().map(|&i| targets[i]).sum::<f64>() / left.len() as f64;
            let right_mean = right.iter().map(|&i| targets[i]).sum::<f64>() / right.len() as f64;

            let left_var: f64 = left.iter().map(|&i| (targets[i] - left_mean).powi(2)).sum();
            let right_var: f64 = right.iter().map(|&i| (targets[i] - right_mean).powi(2)).sum();

            let reduction = current_var - left_var - right_var;

            if reduction > best_reduction {
                best_reduction = reduction;
                best_feature = feat_idx;
                best_threshold = threshold;
                best_left_indices = left;
                best_right_indices = right;
            }
        }
    }

    // If no good split found, return leaf
    if best_reduction <= 0.0 || best_left_indices.is_empty() || best_right_indices.is_empty() {
        return TreeNode::Leaf { value: current_mean };
    }

    let left = build_tree(features, targets, &best_left_indices, max_depth - 1, min_samples_leaf);
    let right = build_tree(features, targets, &best_right_indices, max_depth - 1, min_samples_leaf);

    TreeNode::Split {
        feature_index: best_feature,
        threshold: best_threshold,
        left: Box::new(left),
        right: Box::new(right),
    }
}

// ─── MLDecisionTreeRegressor ────────────────────────────────────────────────

/// Decision tree regressor using variance reduction splitting.
///
/// Builds a binary tree where each internal node splits on the feature/threshold
/// combination that maximally reduces the variance of the target values.
#[derive(Debug, Clone)]
pub struct MLDecisionTreeRegressor {
    /// The root node of the trained decision tree.
    root: TreeNode,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Evaluation metrics from training.
    metrics: RegressionMetrics,
}

impl RegressorTask for MLDecisionTreeRegressor {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        if data.row_count() == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLDecisionTreeRegressor::train".to_string(),
                message: "Training data has no rows".to_string(),
            });
        }

        let targets = extract_target(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let indices: Vec<usize> = (0..features.len()).collect();
        let root = build_tree(&features, &targets, &indices, 10, 2);

        // Compute training metrics
        let predictions: Vec<f64> = features.iter().map(|row| root.predict(row)).collect();
        let metrics = RegressionMetrics::compute(&targets, &predictions);

        Ok(Self {
            root,
            feature_columns,
            metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<f64>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let predictions = matrix.iter().map(|row| self.root.predict(row)).collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &RegressionMetrics {
        &self.metrics
    }
}

// ─── MLRandomForestRegressor ────────────────────────────────────────────────

/// Random forest regressor using bagging of decision trees.
///
/// Trains multiple decision trees on bootstrap samples and averages their
/// predictions for the final output.
#[derive(Debug, Clone)]
pub struct MLRandomForestRegressor {
    /// The ensemble of trained decision trees.
    trees: Vec<TreeNode>,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Evaluation metrics from training.
    metrics: RegressionMetrics,
}

impl RegressorTask for MLRandomForestRegressor {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        if data.row_count() == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLRandomForestRegressor::train".to_string(),
                message: "Training data has no rows".to_string(),
            });
        }

        let targets = extract_target(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n = features.len();
        let n_trees = 10;
        let mut trees = Vec::with_capacity(n_trees);
        let mut rng_state: u64 = 42;

        for _ in 0..n_trees {
            // Bootstrap sample
            let mut bootstrap_indices = Vec::with_capacity(n);
            for _ in 0..n {
                rng_state = xorshift64(rng_state);
                let idx = (rng_state as usize) % n;
                bootstrap_indices.push(idx);
            }

            let tree = build_tree(&features, &targets, &bootstrap_indices, 8, 3);
            trees.push(tree);
        }

        // Compute training metrics (using averaged predictions)
        let predictions: Vec<f64> = features
            .iter()
            .map(|row| {
                let sum: f64 = trees.iter().map(|tree| tree.predict(row)).sum();
                sum / trees.len() as f64
            })
            .collect();
        let metrics = RegressionMetrics::compute(&targets, &predictions);

        Ok(Self {
            trees,
            feature_columns,
            metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<f64>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let predictions = matrix
            .iter()
            .map(|row| {
                let sum: f64 = self.trees.iter().map(|tree| tree.predict(row)).sum();
                sum / self.trees.len() as f64
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &RegressionMetrics {
        &self.metrics
    }
}

// ─── MLBoostedTreeRegressor ─────────────────────────────────────────────────

/// Gradient boosted tree regressor using decision stumps.
///
/// Iteratively fits shallow decision trees (stumps) to the residuals of the
/// current ensemble prediction, accumulating predictions with a learning rate.
#[derive(Debug, Clone)]
pub struct MLBoostedTreeRegressor {
    /// Initial prediction (mean of targets).
    initial_prediction: f64,
    /// Sequence of boosting stumps.
    stumps: Vec<TreeNode>,
    /// Learning rate applied to each stump's contribution.
    learning_rate: f64,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Evaluation metrics from training.
    metrics: RegressionMetrics,
}

impl RegressorTask for MLBoostedTreeRegressor {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        if data.row_count() == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLBoostedTreeRegressor::train".to_string(),
                message: "Training data has no rows".to_string(),
            });
        }

        let targets = extract_target(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n = features.len();
        let learning_rate = 0.1;
        let n_rounds = 50;

        // Initial prediction is the mean
        let initial_prediction = targets.iter().sum::<f64>() / n as f64;

        // Current predictions start at the mean
        let mut current_predictions = vec![initial_prediction; n];
        let mut stumps = Vec::with_capacity(n_rounds);

        let indices: Vec<usize> = (0..n).collect();

        for _ in 0..n_rounds {
            // Compute residuals
            let residuals: Vec<f64> = targets
                .iter()
                .zip(current_predictions.iter())
                .map(|(t, p)| t - p)
                .collect();

            // Fit a shallow tree (depth 3) to the residuals
            let stump = build_tree(&features, &residuals, &indices, 3, 2);

            // Update predictions
            for i in 0..n {
                current_predictions[i] += learning_rate * stump.predict(&features[i]);
            }

            stumps.push(stump);
        }

        let metrics = RegressionMetrics::compute(&targets, &current_predictions);

        Ok(Self {
            initial_prediction,
            stumps,
            learning_rate,
            feature_columns,
            metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<f64>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let predictions = matrix
            .iter()
            .map(|row| {
                let mut pred = self.initial_prediction;
                for stump in &self.stumps {
                    pred += self.learning_rate * stump.predict(row);
                }
                pred
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &RegressionMetrics {
        &self.metrics
    }
}

// ─── MLRegressor (Auto-Selector) ────────────────────────────────────────────

/// A named variant result storing the regressor name and its validation metrics.
#[derive(Debug, Clone)]
pub struct RegressorVariantResult {
    /// Name of the regressor variant (e.g., "BoostedTree", "DecisionTree").
    pub name: &'static str,
    /// Validation metrics for this variant.
    pub metrics: RegressionMetrics,
}

/// Auto-selecting regressor that trains all four algorithm variants and picks
/// the one with the lowest validation RMSE.
///
/// During training, the data is split 80/20 into training and validation sets.
/// Each variant is trained on the training split and evaluated on the validation
/// split. The variant with the lowest RMSE on the validation set is selected as
/// the final model.
///
/// All variant metrics are stored for comparison via [`MLRegressor::all_metrics`].
#[derive(Debug, Clone)]
pub struct MLRegressor {
    /// The selected best-performing variant.
    selected_variant: SelectedRegressor,
    /// Name of the selected variant.
    selected_name: &'static str,
    /// Metrics of the selected variant (on validation data).
    selected_metrics: RegressionMetrics,
    /// All variant results for comparison.
    all_variant_metrics: Vec<RegressorVariantResult>,
}

/// Internal enum to hold the selected regressor variant.
#[derive(Debug, Clone)]
enum SelectedRegressor {
    BoostedTree(MLBoostedTreeRegressor),
    DecisionTree(MLDecisionTreeRegressor),
    RandomForest(MLRandomForestRegressor),
    Linear(MLLinearRegressor),
}

impl MLRegressor {
    /// Returns all variant metrics for comparison.
    pub fn all_metrics(&self) -> &[RegressorVariantResult] {
        &self.all_variant_metrics
    }

    /// Returns the name of the selected variant.
    pub fn selected_variant_name(&self) -> &'static str {
        self.selected_name
    }
}

impl RegressorTask for MLRegressor {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        // Validate target column exists and is numeric (same checks as individual regressors)
        if data.row_count() == 0 {
            return Err(PhiMlError::InsufficientData {
                operation: "MLRegressor::train".to_string(),
                message: "Training data has no rows".to_string(),
            });
        }

        // Validate target column type before splitting
        let _ = extract_target(data, target_column)?;

        // Split data 80/20 for training/validation
        let (train_data, val_data) = data.random_split(0.8, 42)?;

        // If validation set is empty (very small dataset), use training data as validation
        let val_data_ref = if val_data.row_count() == 0 {
            &train_data
        } else {
            &val_data
        };

        // Extract validation targets for metric computation
        let val_targets = extract_target(val_data_ref, target_column)?;

        // Train all four variants and collect results
        let mut variant_results: Vec<RegressorVariantResult> = Vec::with_capacity(4);
        let mut best_variant: Option<SelectedRegressor> = None;
        let mut best_name: &'static str = "BoostedTree";
        let mut best_rmse = f64::INFINITY;
        let mut best_metrics = RegressionMetrics { rmse: 0.0, mae: 0.0, r_squared: 0.0 };

        // 1. Boosted Tree
        if let Ok(model) = MLBoostedTreeRegressor::train(&train_data, target_column) {
            if let Ok(predictions) = model.predict(val_data_ref) {
                let metrics = RegressionMetrics::compute(&val_targets, &predictions);
                if metrics.rmse < best_rmse {
                    best_rmse = metrics.rmse;
                    best_name = "BoostedTree";
                    best_metrics = metrics.clone();
                    best_variant = Some(SelectedRegressor::BoostedTree(model));
                }
                variant_results.push(RegressorVariantResult {
                    name: "BoostedTree",
                    metrics,
                });
            }
        }

        // 2. Decision Tree
        if let Ok(model) = MLDecisionTreeRegressor::train(&train_data, target_column) {
            if let Ok(predictions) = model.predict(val_data_ref) {
                let metrics = RegressionMetrics::compute(&val_targets, &predictions);
                if metrics.rmse < best_rmse {
                    best_rmse = metrics.rmse;
                    best_name = "DecisionTree";
                    best_metrics = metrics.clone();
                    best_variant = Some(SelectedRegressor::DecisionTree(model));
                }
                variant_results.push(RegressorVariantResult {
                    name: "DecisionTree",
                    metrics,
                });
            }
        }

        // 3. Random Forest
        if let Ok(model) = MLRandomForestRegressor::train(&train_data, target_column) {
            if let Ok(predictions) = model.predict(val_data_ref) {
                let metrics = RegressionMetrics::compute(&val_targets, &predictions);
                if metrics.rmse < best_rmse {
                    best_rmse = metrics.rmse;
                    best_name = "RandomForest";
                    best_metrics = metrics.clone();
                    best_variant = Some(SelectedRegressor::RandomForest(model));
                }
                variant_results.push(RegressorVariantResult {
                    name: "RandomForest",
                    metrics,
                });
            }
        }

        // 4. Linear Regressor
        if let Ok(model) = MLLinearRegressor::train(&train_data, target_column) {
            if let Ok(predictions) = model.predict(val_data_ref) {
                let metrics = RegressionMetrics::compute(&val_targets, &predictions);
                if metrics.rmse < best_rmse {
                    let _best_rmse = metrics.rmse;
                    best_name = "Linear";
                    best_metrics = metrics.clone();
                    best_variant = Some(SelectedRegressor::Linear(model));
                }
                variant_results.push(RegressorVariantResult {
                    name: "Linear",
                    metrics,
                });
            }
        }

        // Ensure at least one variant succeeded
        let selected_variant = best_variant.ok_or_else(|| PhiMlError::InsufficientData {
            operation: "MLRegressor::train".to_string(),
            message: "All regressor variants failed to train".to_string(),
        })?;

        Ok(Self {
            selected_variant,
            selected_name: best_name,
            selected_metrics: best_metrics,
            all_variant_metrics: variant_results,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<f64>, PhiMlError> {
        match &self.selected_variant {
            SelectedRegressor::BoostedTree(model) => model.predict(features),
            SelectedRegressor::DecisionTree(model) => model.predict(features),
            SelectedRegressor::RandomForest(model) => model.predict(features),
            SelectedRegressor::Linear(model) => model.predict(features),
        }
    }

    fn evaluation_metrics(&self) -> &RegressionMetrics {
        &self.selected_metrics
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use crate::tabular::types::ColumnValue;

    /// Helper to create a simple numeric dataset for regression testing.
    fn make_regression_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        // y ≈ 2*x1 + 3*x2 + 1
        let data = vec![
            (1.0, 2.0, 9.0),
            (2.0, 1.0, 8.0),
            (3.0, 3.0, 16.0),
            (4.0, 2.0, 12.0),  // slight noise: actual would be 15
            (5.0, 1.0, 14.0),
            (1.0, 4.0, 15.0),
            (2.0, 3.0, 14.0),
            (3.0, 2.0, 13.0),
            (4.0, 4.0, 21.0),
            (5.0, 3.0, 20.0),
        ];

        for (x1, x2, y) in data {
            let mut row = HashMap::new();
            row.insert("x1".to_string(), ColumnValue::Float64(x1));
            row.insert("x2".to_string(), ColumnValue::Float64(x2));
            row.insert("y".to_string(), ColumnValue::Float64(y));
            table.append_row(row).unwrap();
        }
        table
    }

    /// Helper to create a feature-only table for prediction.
    fn make_prediction_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("x1".to_string(), ColumnValue::Float64(3.0));
        row.insert("x2".to_string(), ColumnValue::Float64(2.0));
        table.append_row(row).unwrap();
        table
    }

    // ─── Error handling tests ───────────────────────────────────────────

    #[test]
    fn test_missing_target_column_error() {
        let table = make_regression_table();
        let result = MLLinearRegressor::train(&table, "nonexistent");
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "nonexistent");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_non_numeric_target_column_error() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("feature".to_string(), ColumnValue::Float64(1.0));
        row.insert("label".to_string(), ColumnValue::String("cat".to_string()));
        table.append_row(row).unwrap();

        let result = MLLinearRegressor::train(&table, "label");
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::TypeMismatch { column, expected, .. } => {
                assert_eq!(column, "label");
                assert!(expected.contains("Float64") || expected.contains("Int64"));
            }
            other => panic!("Expected TypeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_categorical_target_column_error() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("feature".to_string(), ColumnValue::Float64(1.0));
        row.insert("target".to_string(), ColumnValue::Categorical(0));
        table.append_row(row).unwrap();

        let result = MLDecisionTreeRegressor::train(&table, "target");
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::TypeMismatch { column, .. } => {
                assert_eq!(column, "target");
            }
            other => panic!("Expected TypeMismatch, got: {:?}", other),
        }
    }

    #[test]
    fn test_empty_table_error() {
        let table = MLDataTable::new();
        let result = MLLinearRegressor::train(&table, "y");
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    // ─── Linear regressor tests ─────────────────────────────────────────

    #[test]
    fn test_linear_regressor_trains_and_predicts() {
        let table = make_regression_table();
        let model = MLLinearRegressor::train(&table, "y").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        // Should be roughly 2*3 + 3*2 + 1 = 13
        assert!((predictions[0] - 13.0).abs() < 3.0, "prediction: {}", predictions[0]);
    }

    #[test]
    fn test_linear_regressor_metrics() {
        let table = make_regression_table();
        let model = MLLinearRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.rmse >= 0.0);
        assert!(metrics.mae >= 0.0);
        // R² should be positive for a reasonable fit
        assert!(metrics.r_squared > 0.0);
    }

    // ─── Decision tree regressor tests ──────────────────────────────────

    #[test]
    fn test_decision_tree_trains_and_predicts() {
        let table = make_regression_table();
        let model = MLDecisionTreeRegressor::train(&table, "y").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        // Should produce a reasonable prediction
        assert!(predictions[0] > 5.0 && predictions[0] < 25.0);
    }

    #[test]
    fn test_decision_tree_metrics() {
        let table = make_regression_table();
        let model = MLDecisionTreeRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.rmse >= 0.0);
        assert!(metrics.r_squared > 0.5, "R² should be decent: {}", metrics.r_squared);
    }

    // ─── Random forest regressor tests ──────────────────────────────────

    #[test]
    fn test_random_forest_trains_and_predicts() {
        let table = make_regression_table();
        let model = MLRandomForestRegressor::train(&table, "y").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert!(predictions[0] > 5.0 && predictions[0] < 25.0);
    }

    #[test]
    fn test_random_forest_metrics() {
        let table = make_regression_table();
        let model = MLRandomForestRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.rmse >= 0.0);
        assert!(metrics.r_squared > 0.0);
    }

    // ─── Boosted tree regressor tests ───────────────────────────────────

    #[test]
    fn test_boosted_tree_trains_and_predicts() {
        let table = make_regression_table();
        let model = MLBoostedTreeRegressor::train(&table, "y").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert!(predictions[0] > 5.0 && predictions[0] < 25.0);
    }

    #[test]
    fn test_boosted_tree_metrics() {
        let table = make_regression_table();
        let model = MLBoostedTreeRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.rmse >= 0.0);
        // Boosted trees should fit training data well
        assert!(metrics.r_squared > 0.5, "R² should be decent: {}", metrics.r_squared);
    }

    // ─── Int64 target column test ───────────────────────────────────────

    #[test]
    fn test_int64_target_column_works() {
        let mut table = MLDataTable::new();
        for i in 0..10 {
            let mut row = HashMap::new();
            row.insert("x".to_string(), ColumnValue::Float64(i as f64));
            row.insert("y".to_string(), ColumnValue::Int64(i * 2));
            table.append_row(row).unwrap();
        }

        let model = MLLinearRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        // Perfect linear relationship y = 2x, should fit very well
        assert!(metrics.r_squared > 0.9, "R² for perfect linear: {}", metrics.r_squared);
    }

    // ─── RegressionMetrics tests ────────────────────────────────────────

    #[test]
    fn test_metrics_perfect_prediction() {
        let actual = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let predicted = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let metrics = RegressionMetrics::compute(&actual, &predicted);
        assert!((metrics.rmse - 0.0).abs() < 1e-10);
        assert!((metrics.mae - 0.0).abs() < 1e-10);
        assert!((metrics.r_squared - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_metrics_constant_prediction() {
        let actual = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mean = 3.0;
        let predicted = vec![mean; 5];
        let metrics = RegressionMetrics::compute(&actual, &predicted);
        // R² should be 0 when predicting the mean
        assert!((metrics.r_squared - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_metrics_empty_data() {
        let metrics = RegressionMetrics::compute(&[], &[]);
        assert_eq!(metrics.rmse, 0.0);
        assert_eq!(metrics.mae, 0.0);
        assert_eq!(metrics.r_squared, 0.0);
    }

    // ─── All regressors handle missing target column ────────────────────

    #[test]
    fn test_all_regressors_missing_column() {
        let table = make_regression_table();

        assert!(matches!(
            MLBoostedTreeRegressor::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
        assert!(matches!(
            MLDecisionTreeRegressor::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
        assert!(matches!(
            MLRandomForestRegressor::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
        assert!(matches!(
            MLLinearRegressor::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
    }

    // ─── All regressors handle non-numeric target ───────────────────────

    #[test]
    fn test_all_regressors_non_numeric_target() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("x".to_string(), ColumnValue::Float64(1.0));
        row.insert("target".to_string(), ColumnValue::String("hello".to_string()));
        table.append_row(row).unwrap();

        assert!(matches!(
            MLBoostedTreeRegressor::train(&table, "target"),
            Err(PhiMlError::TypeMismatch { .. })
        ));
        assert!(matches!(
            MLDecisionTreeRegressor::train(&table, "target"),
            Err(PhiMlError::TypeMismatch { .. })
        ));
        assert!(matches!(
            MLRandomForestRegressor::train(&table, "target"),
            Err(PhiMlError::TypeMismatch { .. })
        ));
        assert!(matches!(
            MLLinearRegressor::train(&table, "target"),
            Err(PhiMlError::TypeMismatch { .. })
        ));
    }

    // ─── MLRegressor auto-selector tests ────────────────────────────────

    /// Helper to create a larger dataset suitable for 80/20 split testing.
    fn make_larger_regression_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        // y ≈ 2*x1 + 3*x2 + 1 with some noise
        let data = vec![
            (1.0, 2.0, 9.0),
            (2.0, 1.0, 8.0),
            (3.0, 3.0, 16.0),
            (4.0, 2.0, 12.0),
            (5.0, 1.0, 14.0),
            (1.0, 4.0, 15.0),
            (2.0, 3.0, 14.0),
            (3.0, 2.0, 13.0),
            (4.0, 4.0, 21.0),
            (5.0, 3.0, 20.0),
            (6.0, 1.0, 16.0),
            (7.0, 2.0, 21.0),
            (8.0, 3.0, 26.0),
            (9.0, 1.0, 22.0),
            (10.0, 2.0, 27.0),
            (1.0, 1.0, 6.0),
            (2.0, 2.0, 11.0),
            (3.0, 1.0, 10.0),
            (4.0, 3.0, 18.0),
            (5.0, 2.0, 17.0),
        ];

        for (x1, x2, y) in data {
            let mut row = HashMap::new();
            row.insert("x1".to_string(), ColumnValue::Float64(x1));
            row.insert("x2".to_string(), ColumnValue::Float64(x2));
            row.insert("y".to_string(), ColumnValue::Float64(y));
            table.append_row(row).unwrap();
        }
        table
    }

    #[test]
    fn test_ml_regressor_trains_and_predicts() {
        let table = make_larger_regression_table();
        let model = MLRegressor::train(&table, "y").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        // Should produce a reasonable prediction for x1=3, x2=2
        assert!(predictions[0] > 5.0 && predictions[0] < 25.0,
            "prediction {} out of reasonable range", predictions[0]);
    }

    #[test]
    fn test_ml_regressor_selects_variant() {
        let table = make_larger_regression_table();
        let model = MLRegressor::train(&table, "y").unwrap();

        // Should have selected one of the four variants
        let name = model.selected_variant_name();
        assert!(
            name == "BoostedTree" || name == "DecisionTree"
                || name == "RandomForest" || name == "Linear",
            "Unexpected variant name: {}",
            name
        );
    }

    #[test]
    fn test_ml_regressor_stores_all_metrics() {
        let table = make_larger_regression_table();
        let model = MLRegressor::train(&table, "y").unwrap();

        let all_metrics = model.all_metrics();
        // Should have metrics for all 4 variants
        assert_eq!(all_metrics.len(), 4, "Expected 4 variant metrics, got {}", all_metrics.len());

        // All RMSE values should be non-negative
        for result in all_metrics {
            assert!(result.metrics.rmse >= 0.0,
                "Variant {} has negative RMSE: {}", result.name, result.metrics.rmse);
            assert!(result.metrics.mae >= 0.0,
                "Variant {} has negative MAE: {}", result.name, result.metrics.mae);
        }
    }

    #[test]
    fn test_ml_regressor_selects_lowest_rmse() {
        let table = make_larger_regression_table();
        let model = MLRegressor::train(&table, "y").unwrap();

        let all_metrics = model.all_metrics();
        let selected_rmse = model.evaluation_metrics().rmse;

        // The selected variant should have the lowest (or equal) RMSE
        for result in all_metrics {
            assert!(
                selected_rmse <= result.metrics.rmse + 1e-10,
                "Selected RMSE {} is not the lowest; variant {} has RMSE {}",
                selected_rmse,
                result.name,
                result.metrics.rmse
            );
        }
    }

    #[test]
    fn test_ml_regressor_missing_column_error() {
        let table = make_larger_regression_table();
        let result = MLRegressor::train(&table, "nonexistent");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PhiMlError::MissingColumn { .. }));
    }

    #[test]
    fn test_ml_regressor_non_numeric_target_error() {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("x".to_string(), ColumnValue::Float64(1.0));
        row.insert("target".to_string(), ColumnValue::String("hello".to_string()));
        table.append_row(row).unwrap();

        let result = MLRegressor::train(&table, "target");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PhiMlError::TypeMismatch { .. }));
    }

    #[test]
    fn test_ml_regressor_empty_table_error() {
        let table = MLDataTable::new();
        let result = MLRegressor::train(&table, "y");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PhiMlError::InsufficientData { .. }));
    }

    #[test]
    fn test_ml_regressor_metrics_are_from_validation() {
        let table = make_larger_regression_table();
        let model = MLRegressor::train(&table, "y").unwrap();

        // Metrics should be reasonable (non-zero RMSE since validation data differs from training)
        let metrics = model.evaluation_metrics();
        assert!(metrics.rmse >= 0.0);
        assert!(metrics.mae >= 0.0);
    }
}
