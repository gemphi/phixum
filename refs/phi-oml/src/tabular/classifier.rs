//! Tabular classification task models.
//!
//! Provides the `ClassifierTask` trait and four algorithm implementations:
//! - `MLBoostedTreeClassifier` — gradient boosting with one-vs-rest decision stumps
//! - `MLDecisionTreeClassifier` — basic decision tree with Gini impurity splitting
//! - `MLRandomForestClassifier` — ensemble of decision trees with bagging
//! - `MLLogisticRegressionClassifier` — one-vs-rest logistic regression with gradient descent
//!
//! All classifiers work with numeric features (Float64/Int64 columns) from `MLDataTable`.

use crate::error::PhiMlError;
use super::data_table::MLDataTable;
use super::types::{Column, ColumnType};

// ─── Metrics ────────────────────────────────────────────────────────────────

/// Classification evaluation metrics computed on training data.
#[derive(Debug, Clone)]
pub struct ClassificationMetrics {
    /// Overall accuracy (correct predictions / total predictions).
    pub accuracy: f64,
    /// Macro-averaged precision across all classes.
    pub precision: f64,
    /// Macro-averaged recall across all classes.
    pub recall: f64,
    /// Macro-averaged F1 score across all classes.
    pub f1_score: f64,
    /// Confusion matrix: rows are actual classes, columns are predicted classes.
    pub confusion_matrix: Vec<Vec<usize>>,
}

impl ClassificationMetrics {
    /// Computes classification metrics from actual and predicted class labels.
    pub fn compute(actual: &[usize], predicted: &[usize], n_classes: usize) -> Self {
        if actual.is_empty() || n_classes == 0 {
            return Self {
                accuracy: 0.0,
                precision: 0.0,
                recall: 0.0,
                f1_score: 0.0,
                confusion_matrix: vec![],
            };
        }

        // Build confusion matrix
        let mut confusion_matrix = vec![vec![0usize; n_classes]; n_classes];
        for (&a, &p) in actual.iter().zip(predicted.iter()) {
            if a < n_classes && p < n_classes {
                confusion_matrix[a][p] += 1;
            }
        }

        // Accuracy
        let correct: usize = actual.iter().zip(predicted.iter()).filter(|(a, p)| a == p).count();
        let accuracy = correct as f64 / actual.len() as f64;

        // Per-class precision and recall
        let mut total_precision = 0.0;
        let mut total_recall = 0.0;
        let mut valid_classes = 0;

        for c in 0..n_classes {
            let tp = confusion_matrix[c][c];
            let fp: usize = (0..n_classes).filter(|&r| r != c).map(|r| confusion_matrix[r][c]).sum();
            let fn_: usize = (0..n_classes).filter(|&col| col != c).map(|col| confusion_matrix[c][col]).sum();

            if tp + fp > 0 || tp + fn_ > 0 {
                valid_classes += 1;
                let prec = if tp + fp > 0 { tp as f64 / (tp + fp) as f64 } else { 0.0 };
                let rec = if tp + fn_ > 0 { tp as f64 / (tp + fn_) as f64 } else { 0.0 };
                total_precision += prec;
                total_recall += rec;
            }
        }

        let precision = if valid_classes > 0 { total_precision / valid_classes as f64 } else { 0.0 };
        let recall = if valid_classes > 0 { total_recall / valid_classes as f64 } else { 0.0 };
        let f1_score = if precision + recall > 0.0 {
            2.0 * precision * recall / (precision + recall)
        } else {
            0.0
        };

        Self { accuracy, precision, recall, f1_score, confusion_matrix }
    }
}

// ─── Trait ──────────────────────────────────────────────────────────────────

/// Common trait for all tabular classification models.
pub trait ClassifierTask: Sized {
    /// Trains the classifier on the given data table using the specified target column.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::MissingColumn` if `target_column` does not exist.
    /// Returns `PhiMlError::InsufficientData` if fewer than 2 distinct classes exist.
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError>;

    /// Predicts class labels for each row in the input feature table.
    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError>;

    /// Returns the evaluation metrics computed during training.
    fn evaluation_metrics(&self) -> &ClassificationMetrics;
}

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Extracts the target column as class label indices and the list of distinct classes.
/// Supports String, Int64, Float64, and Categorical columns (converting to string labels).
fn extract_target_classes(
    data: &MLDataTable,
    target_column: &str,
) -> Result<(Vec<usize>, Vec<String>), PhiMlError> {
    let col = data.column(target_column).ok_or_else(|| PhiMlError::MissingColumn {
        operation: "ClassifierTask::train".to_string(),
        column: target_column.to_string(),
    })?;

    let labels: Vec<String> = match col {
        Column::String(values) => values.clone(),
        Column::Int64(values) => values.iter().map(|v| v.to_string()).collect(),
        Column::Float64(values) => values.iter().map(|v| v.to_string()).collect(),
        Column::Categorical { values, categories } => {
            values.iter().map(|&idx| categories[idx].clone()).collect()
        }
    };

    // Build distinct class list
    let mut classes: Vec<String> = Vec::new();
    for label in &labels {
        if !classes.contains(label) {
            classes.push(label.clone());
        }
    }
    classes.sort();

    if classes.len() < 2 {
        return Err(PhiMlError::InsufficientData {
            operation: "ClassifierTask::train".to_string(),
            message: format!(
                "Target column '{}' has fewer than 2 distinct classes (found {})",
                target_column,
                classes.len()
            ),
        });
    }

    // Map labels to indices
    let indices: Vec<usize> = labels
        .iter()
        .map(|label| classes.iter().position(|c| c == label).unwrap())
        .collect();

    Ok((indices, classes))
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

// ─── Decision Tree Internals (Classification) ───────────────────────────────

/// A node in a classification decision tree.
#[derive(Debug, Clone)]
enum ClassTreeNode {
    /// Leaf node that predicts a class index.
    Leaf { class: usize },
    /// Internal split node.
    Split {
        feature_index: usize,
        threshold: f64,
        left: Box<ClassTreeNode>,
        right: Box<ClassTreeNode>,
    },
}

impl ClassTreeNode {
    /// Predicts a class index for a single feature row.
    fn predict(&self, features: &[f64]) -> usize {
        match self {
            ClassTreeNode::Leaf { class } => *class,
            ClassTreeNode::Split { feature_index, threshold, left, right } => {
                if features[*feature_index] <= *threshold {
                    left.predict(features)
                } else {
                    right.predict(features)
                }
            }
        }
    }
}

/// Computes Gini impurity for a set of class counts.
fn gini_impurity(class_counts: &[usize], total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let mut impurity = 1.0;
    for &count in class_counts {
        let p = count as f64 / total as f64;
        impurity -= p * p;
    }
    impurity
}

/// Returns the majority class index from a set of indices.
fn majority_class(targets: &[usize], indices: &[usize], n_classes: usize) -> usize {
    let mut counts = vec![0usize; n_classes];
    for &i in indices {
        counts[targets[i]] += 1;
    }
    counts
        .iter()
        .enumerate()
        .max_by_key(|(_, &c)| c)
        .map(|(idx, _)| idx)
        .unwrap_or(0)
}

/// Builds a classification decision tree using Gini impurity splitting.
fn build_class_tree(
    features: &[Vec<f64>],
    targets: &[usize],
    indices: &[usize],
    n_classes: usize,
    max_depth: usize,
    min_samples_leaf: usize,
) -> ClassTreeNode {
    // Base cases: return leaf with majority class
    if indices.len() <= min_samples_leaf || max_depth == 0 {
        let class = majority_class(targets, indices, n_classes);
        return ClassTreeNode::Leaf { class };
    }

    let n_features = if features.is_empty() { 0 } else { features[0].len() };
    if n_features == 0 {
        let class = majority_class(targets, indices, n_classes);
        return ClassTreeNode::Leaf { class };
    }

    // Check if all samples have the same class
    let first_class = targets[indices[0]];
    if indices.iter().all(|&i| targets[i] == first_class) {
        return ClassTreeNode::Leaf { class: first_class };
    }

    // Compute current Gini impurity
    let mut current_counts = vec![0usize; n_classes];
    for &i in indices {
        current_counts[targets[i]] += 1;
    }
    let current_gini = gini_impurity(&current_counts, indices.len());

    if current_gini < 1e-12 {
        let class = majority_class(targets, indices, n_classes);
        return ClassTreeNode::Leaf { class };
    }

    // Find best split
    let mut best_feature = 0;
    let mut best_threshold = 0.0;
    let mut best_gain = 0.0;
    let mut best_left_indices = Vec::new();
    let mut best_right_indices = Vec::new();

    for feat_idx in 0..n_features {
        let mut values: Vec<f64> = indices.iter().map(|&i| features[i][feat_idx]).collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        values.dedup();

        if values.len() < 2 {
            continue;
        }

        // Try midpoints between consecutive unique values (sample up to 20)
        let step = ((values.len() - 1).max(1)) / 20_usize.min(values.len() - 1);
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

            // Compute weighted Gini impurity of the split
            let mut left_counts = vec![0usize; n_classes];
            for &i in &left {
                left_counts[targets[i]] += 1;
            }
            let mut right_counts = vec![0usize; n_classes];
            for &i in &right {
                right_counts[targets[i]] += 1;
            }

            let left_gini = gini_impurity(&left_counts, left.len());
            let right_gini = gini_impurity(&right_counts, right.len());
            let n = indices.len() as f64;
            let weighted_gini =
                (left.len() as f64 / n) * left_gini + (right.len() as f64 / n) * right_gini;
            let gain = current_gini - weighted_gini;

            if gain > best_gain {
                best_gain = gain;
                best_feature = feat_idx;
                best_threshold = threshold;
                best_left_indices = left;
                best_right_indices = right;
            }
        }
    }

    // If no good split found, return leaf
    if best_gain <= 0.0 || best_left_indices.is_empty() || best_right_indices.is_empty() {
        let class = majority_class(targets, indices, n_classes);
        return ClassTreeNode::Leaf { class };
    }

    let left = build_class_tree(
        features, targets, &best_left_indices, n_classes, max_depth - 1, min_samples_leaf,
    );
    let right = build_class_tree(
        features, targets, &best_right_indices, n_classes, max_depth - 1, min_samples_leaf,
    );

    ClassTreeNode::Split {
        feature_index: best_feature,
        threshold: best_threshold,
        left: Box::new(left),
        right: Box::new(right),
    }
}

// ─── MLDecisionTreeClassifier ───────────────────────────────────────────────

/// Decision tree classifier using Gini impurity splitting.
///
/// Builds a binary tree where each internal node splits on the feature/threshold
/// combination that maximally reduces the Gini impurity of the class distribution.
#[derive(Debug, Clone)]
pub struct MLDecisionTreeClassifier {
    /// The root node of the trained decision tree.
    root: ClassTreeNode,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Ordered list of class labels.
    classes: Vec<String>,
    /// Evaluation metrics from training.
    metrics: ClassificationMetrics,
}

impl ClassifierTask for MLDecisionTreeClassifier {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        let (targets, classes) = extract_target_classes(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n_classes = classes.len();
        let indices: Vec<usize> = (0..features.len()).collect();
        let root = build_class_tree(&features, &targets, &indices, n_classes, 10, 2);

        // Compute training metrics
        let predictions: Vec<usize> = features.iter().map(|row| root.predict(row)).collect();
        let metrics = ClassificationMetrics::compute(&targets, &predictions, n_classes);

        Ok(Self { root, feature_columns, classes, metrics })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let predictions = matrix
            .iter()
            .map(|row| {
                let class_idx = self.root.predict(row);
                self.classes[class_idx].clone()
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &ClassificationMetrics {
        &self.metrics
    }
}

// ─── MLRandomForestClassifier ───────────────────────────────────────────────

/// Random forest classifier using bagging of decision trees.
///
/// Trains multiple decision trees on bootstrap samples and uses majority
/// voting for the final prediction.
#[derive(Debug, Clone)]
pub struct MLRandomForestClassifier {
    /// The ensemble of trained decision trees.
    trees: Vec<ClassTreeNode>,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Ordered list of class labels.
    classes: Vec<String>,
    /// Evaluation metrics from training.
    metrics: ClassificationMetrics,
}

impl ClassifierTask for MLRandomForestClassifier {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        let (targets, classes) = extract_target_classes(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n = features.len();
        let n_classes = classes.len();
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

            let tree = build_class_tree(
                &features, &targets, &bootstrap_indices, n_classes, 8, 3,
            );
            trees.push(tree);
        }

        // Compute training metrics using majority voting
        let predictions: Vec<usize> = features
            .iter()
            .map(|row| {
                let mut votes = vec![0usize; n_classes];
                for tree in &trees {
                    votes[tree.predict(row)] += 1;
                }
                votes.iter().enumerate().max_by_key(|(_, &v)| v).map(|(i, _)| i).unwrap_or(0)
            })
            .collect();
        let metrics = ClassificationMetrics::compute(&targets, &predictions, n_classes);

        Ok(Self { trees, feature_columns, classes, metrics })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let n_classes = self.classes.len();
        let predictions = matrix
            .iter()
            .map(|row| {
                let mut votes = vec![0usize; n_classes];
                for tree in &self.trees {
                    votes[tree.predict(row)] += 1;
                }
                let class_idx = votes.iter().enumerate().max_by_key(|(_, &v)| v).map(|(i, _)| i).unwrap_or(0);
                self.classes[class_idx].clone()
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &ClassificationMetrics {
        &self.metrics
    }
}

// ─── MLBoostedTreeClassifier ────────────────────────────────────────────────

/// Gradient boosted tree classifier using one-vs-rest decision stumps.
///
/// For each class, trains a sequence of shallow decision trees on the residuals
/// of a logistic loss function, then combines predictions across all classes.
#[derive(Debug, Clone)]
pub struct MLBoostedTreeClassifier {
    /// Per-class boosting stumps. stumps[class_idx] = Vec of trees for that class.
    stumps: Vec<Vec<BoostTreeNode>>,
    /// Per-class initial log-odds.
    initial_scores: Vec<f64>,
    /// Learning rate applied to each stump's contribution.
    learning_rate: f64,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Ordered list of class labels.
    classes: Vec<String>,
    /// Evaluation metrics from training.
    metrics: ClassificationMetrics,
}

/// Sigmoid function.
fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// A simple regression tree node used for boosting residuals.
#[derive(Debug, Clone)]
enum BoostTreeNode {
    Leaf { value: f64 },
    Split {
        feature_index: usize,
        threshold: f64,
        left: Box<BoostTreeNode>,
        right: Box<BoostTreeNode>,
    },
}

impl BoostTreeNode {
    fn predict(&self, features: &[f64]) -> f64 {
        match self {
            BoostTreeNode::Leaf { value } => *value,
            BoostTreeNode::Split { feature_index, threshold, left, right } => {
                if features[*feature_index] <= *threshold {
                    left.predict(features)
                } else {
                    right.predict(features)
                }
            }
        }
    }
}

/// Builds a shallow regression tree for boosting residuals.
fn build_boost_tree(
    features: &[Vec<f64>],
    residuals: &[f64],
    indices: &[usize],
    max_depth: usize,
) -> BoostTreeNode {
    if indices.is_empty() {
        return BoostTreeNode::Leaf { value: 0.0 };
    }

    let mean = indices.iter().map(|&i| residuals[i]).sum::<f64>() / indices.len() as f64;

    if indices.len() <= 2 || max_depth == 0 {
        return BoostTreeNode::Leaf { value: mean };
    }

    let n_features = if features.is_empty() { 0 } else { features[0].len() };
    if n_features == 0 {
        return BoostTreeNode::Leaf { value: mean };
    }

    // Compute current variance
    let current_var: f64 = indices.iter().map(|&i| (residuals[i] - mean).powi(2)).sum();
    if current_var < 1e-12 {
        return BoostTreeNode::Leaf { value: mean };
    }

    let mut best_feature = 0;
    let mut best_threshold = 0.0;
    let mut best_reduction = 0.0;
    let mut best_left = Vec::new();
    let mut best_right = Vec::new();

    for feat_idx in 0..n_features {
        let mut values: Vec<f64> = indices.iter().map(|&i| features[i][feat_idx]).collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        values.dedup();

        if values.len() < 2 {
            continue;
        }

        let step = ((values.len() - 1).max(1)) / 10_usize.min(values.len() - 1);
        let step = step.max(1);

        for i in (0..values.len() - 1).step_by(step) {
            let threshold = (values[i] + values[i + 1]) / 2.0;

            let left: Vec<usize> = indices.iter().filter(|&&idx| features[idx][feat_idx] <= threshold).copied().collect();
            let right: Vec<usize> = indices.iter().filter(|&&idx| features[idx][feat_idx] > threshold).copied().collect();

            if left.is_empty() || right.is_empty() {
                continue;
            }

            let left_mean = left.iter().map(|&i| residuals[i]).sum::<f64>() / left.len() as f64;
            let right_mean = right.iter().map(|&i| residuals[i]).sum::<f64>() / right.len() as f64;
            let left_var: f64 = left.iter().map(|&i| (residuals[i] - left_mean).powi(2)).sum();
            let right_var: f64 = right.iter().map(|&i| (residuals[i] - right_mean).powi(2)).sum();
            let reduction = current_var - left_var - right_var;

            if reduction > best_reduction {
                best_reduction = reduction;
                best_feature = feat_idx;
                best_threshold = threshold;
                best_left = left;
                best_right = right;
            }
        }
    }

    if best_reduction <= 0.0 || best_left.is_empty() || best_right.is_empty() {
        return BoostTreeNode::Leaf { value: mean };
    }

    let left = build_boost_tree(features, residuals, &best_left, max_depth - 1);
    let right = build_boost_tree(features, residuals, &best_right, max_depth - 1);

    BoostTreeNode::Split {
        feature_index: best_feature,
        threshold: best_threshold,
        left: Box::new(left),
        right: Box::new(right),
    }
}

impl ClassifierTask for MLBoostedTreeClassifier {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        let (targets, classes) = extract_target_classes(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n = features.len();
        let n_classes = classes.len();
        let learning_rate = 0.1;
        let n_rounds = 30;

        // One-vs-rest: for each class, train a boosted regression on binary targets
        let mut all_stumps: Vec<Vec<BoostTreeNode>> = Vec::with_capacity(n_classes);
        let mut initial_scores = Vec::with_capacity(n_classes);

        let indices: Vec<usize> = (0..n).collect();

        for c in 0..n_classes {
            // Binary targets: 1.0 if class == c, else 0.0
            let binary_targets: Vec<f64> = targets.iter().map(|&t| if t == c { 1.0 } else { 0.0 }).collect();
            let pos_count = binary_targets.iter().filter(|&&v| v == 1.0).count();
            let initial = if pos_count > 0 && pos_count < n {
                (pos_count as f64 / (n - pos_count) as f64).ln()
            } else {
                0.0
            };
            initial_scores.push(initial);

            let mut current_scores = vec![initial; n];
            let mut stumps = Vec::with_capacity(n_rounds);

            for _ in 0..n_rounds {
                // Compute residuals (gradient of log loss)
                let residuals: Vec<f64> = (0..n)
                    .map(|i| binary_targets[i] - sigmoid(current_scores[i]))
                    .collect();

                let stump = build_boost_tree(&features, &residuals, &indices, 3);

                for i in 0..n {
                    current_scores[i] += learning_rate * stump.predict(&features[i]);
                }

                stumps.push(stump);
            }

            all_stumps.push(stumps);
        }

        // Compute training predictions
        let predictions: Vec<usize> = (0..n)
            .map(|i| {
                let mut best_class = 0;
                let mut best_score = f64::NEG_INFINITY;
                for c in 0..n_classes {
                    let mut score = initial_scores[c];
                    for stump in &all_stumps[c] {
                        score += learning_rate * stump.predict(&features[i]);
                    }
                    if score > best_score {
                        best_score = score;
                        best_class = c;
                    }
                }
                best_class
            })
            .collect();
        let metrics = ClassificationMetrics::compute(&targets, &predictions, n_classes);

        Ok(Self {
            stumps: all_stumps,
            initial_scores,
            learning_rate,
            feature_columns,
            classes,
            metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let n_classes = self.classes.len();
        let predictions = matrix
            .iter()
            .map(|row| {
                let mut best_class = 0;
                let mut best_score = f64::NEG_INFINITY;
                for c in 0..n_classes {
                    let mut score = self.initial_scores[c];
                    for stump in &self.stumps[c] {
                        score += self.learning_rate * stump.predict(row);
                    }
                    if score > best_score {
                        best_score = score;
                        best_class = c;
                    }
                }
                self.classes[best_class].clone()
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &ClassificationMetrics {
        &self.metrics
    }
}

// ─── MLLogisticRegressionClassifier ─────────────────────────────────────────

/// One-vs-rest logistic regression classifier with gradient descent.
///
/// For each class, trains a binary logistic regression model. Predictions
/// are made by selecting the class with the highest predicted probability.
#[derive(Debug, Clone)]
pub struct MLLogisticRegressionClassifier {
    /// Per-class weight vectors. weights[class_idx] = feature weights for that class.
    weights: Vec<Vec<f64>>,
    /// Per-class bias terms.
    biases: Vec<f64>,
    /// Feature column names used during training.
    feature_columns: Vec<String>,
    /// Ordered list of class labels.
    classes: Vec<String>,
    /// Evaluation metrics from training.
    metrics: ClassificationMetrics,
}

impl ClassifierTask for MLLogisticRegressionClassifier {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        let (targets, classes) = extract_target_classes(data, target_column)?;
        let (features, feature_columns) = extract_features(data, target_column);

        let n = features.len();
        let n_classes = classes.len();
        let n_features = feature_columns.len();
        let learning_rate = 0.1;
        let iterations = 500;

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

        // One-vs-rest: train a logistic regression for each class
        let mut all_weights = Vec::with_capacity(n_classes);
        let mut all_biases = Vec::with_capacity(n_classes);

        for c in 0..n_classes {
            let binary_targets: Vec<f64> = targets.iter().map(|&t| if t == c { 1.0 } else { 0.0 }).collect();

            let mut w = vec![0.0; n_features];
            let mut b = 0.0;

            for _ in 0..iterations {
                let mut grad_w = vec![0.0; n_features];
                let mut grad_b = 0.0;

                for i in 0..n {
                    let z: f64 = normalized[i].iter().zip(w.iter()).map(|(x, wi)| x * wi).sum::<f64>() + b;
                    let pred = sigmoid(z);
                    let error = pred - binary_targets[i];

                    for j in 0..n_features {
                        grad_w[j] += error * normalized[i][j];
                    }
                    grad_b += error;
                }

                for j in 0..n_features {
                    w[j] -= learning_rate * grad_w[j] / n as f64;
                }
                b -= learning_rate * grad_b / n as f64;
            }

            // Convert weights back to original scale
            let final_w: Vec<f64> = w.iter().enumerate().map(|(i, &wi)| wi / stds[i]).collect();
            let final_b = b - final_w.iter().enumerate().map(|(i, &wi)| wi * means[i]).sum::<f64>();

            all_weights.push(final_w);
            all_biases.push(final_b);
        }

        // Compute training predictions
        let predictions: Vec<usize> = (0..n)
            .map(|i| {
                let mut best_class = 0;
                let mut best_score = f64::NEG_INFINITY;
                for c in 0..n_classes {
                    let score: f64 = features[i].iter().zip(all_weights[c].iter()).map(|(x, w)| x * w).sum::<f64>() + all_biases[c];
                    if score > best_score {
                        best_score = score;
                        best_class = c;
                    }
                }
                best_class
            })
            .collect();
        let metrics = ClassificationMetrics::compute(&targets, &predictions, n_classes);

        Ok(Self {
            weights: all_weights,
            biases: all_biases,
            feature_columns,
            classes,
            metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError> {
        let matrix = extract_prediction_features(features, &self.feature_columns);
        let n_classes = self.classes.len();
        let predictions = matrix
            .iter()
            .map(|row| {
                let mut best_class = 0;
                let mut best_score = f64::NEG_INFINITY;
                for c in 0..n_classes {
                    let score: f64 = row.iter().zip(self.weights[c].iter()).map(|(x, w)| x * w).sum::<f64>() + self.biases[c];
                    if score > best_score {
                        best_score = score;
                        best_class = c;
                    }
                }
                self.classes[best_class].clone()
            })
            .collect();
        Ok(predictions)
    }

    fn evaluation_metrics(&self) -> &ClassificationMetrics {
        &self.metrics
    }
}

// ─── MLClassifier (Auto-Selector) ───────────────────────────────────────────

/// Identifies which classifier variant was selected by the auto-selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassifierVariant {
    BoostedTree,
    DecisionTree,
    RandomForest,
    LogisticRegression,
}

impl ClassifierVariant {
    /// Returns the human-readable name of this variant.
    pub fn name(&self) -> &'static str {
        match self {
            ClassifierVariant::BoostedTree => "BoostedTree",
            ClassifierVariant::DecisionTree => "DecisionTree",
            ClassifierVariant::RandomForest => "RandomForest",
            ClassifierVariant::LogisticRegression => "LogisticRegression",
        }
    }
}

/// Internal enum holding the selected classifier variant.
#[derive(Debug, Clone)]
enum SelectedClassifier {
    BoostedTree(MLBoostedTreeClassifier),
    DecisionTree(MLDecisionTreeClassifier),
    RandomForest(MLRandomForestClassifier),
    LogisticRegression(MLLogisticRegressionClassifier),
}

impl SelectedClassifier {
    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError> {
        match self {
            SelectedClassifier::BoostedTree(c) => c.predict(features),
            SelectedClassifier::DecisionTree(c) => c.predict(features),
            SelectedClassifier::RandomForest(c) => c.predict(features),
            SelectedClassifier::LogisticRegression(c) => c.predict(features),
        }
    }

    fn evaluation_metrics(&self) -> &ClassificationMetrics {
        match self {
            SelectedClassifier::BoostedTree(c) => c.evaluation_metrics(),
            SelectedClassifier::DecisionTree(c) => c.evaluation_metrics(),
            SelectedClassifier::RandomForest(c) => c.evaluation_metrics(),
            SelectedClassifier::LogisticRegression(c) => c.evaluation_metrics(),
        }
    }
}

/// Auto-selecting classifier that trains all four algorithm variants on an 80/20
/// train/validation split and selects the variant with the highest validation accuracy.
///
/// After training, the selected variant is used for predictions. All variant metrics
/// are stored for comparison via [`MLClassifier::all_metrics`].
#[derive(Debug, Clone)]
pub struct MLClassifier {
    /// The selected best-performing classifier variant.
    selected: SelectedClassifier,
    /// Which variant was selected.
    selected_variant: ClassifierVariant,
    /// Validation metrics for all trained variants: (variant_name, metrics).
    comparison_metrics: Vec<(ClassifierVariant, ClassificationMetrics)>,
}

impl MLClassifier {
    /// Returns which classifier variant was selected as the best performer.
    pub fn selected_variant(&self) -> ClassifierVariant {
        self.selected_variant
    }

    /// Returns all variant metrics for comparison.
    ///
    /// Each entry contains the variant identifier and its validation metrics.
    pub fn all_metrics(&self) -> &[(ClassifierVariant, ClassificationMetrics)] {
        &self.comparison_metrics
    }
}

impl ClassifierTask for MLClassifier {
    fn train(data: &MLDataTable, target_column: &str) -> Result<Self, PhiMlError> {
        // 1. Validate target_column exists and has >= 2 distinct values
        //    (this is done inside each variant's train, but we validate early for a clear error)
        let (_, all_classes) = extract_target_classes(data, target_column)?;

        // 2. Split data into train (80%) / validation (20%)
        let (train_data, val_data) = data.random_split(0.8, 42)?;

        // If validation set is too small (< 2 rows or < 2 classes), use the full data for both
        let val_has_enough_classes = if val_data.row_count() < 2 {
            false
        } else {
            // Check if validation set has at least 2 distinct classes
            extract_target_classes(&val_data, target_column).is_ok()
        };

        let (train_ref, val_ref) = if !val_has_enough_classes {
            (data, data)
        } else {
            (&train_data, &val_data)
        };

        // 3. Train all four variants on the training split
        let boosted = MLBoostedTreeClassifier::train(train_ref, target_column)?;
        let decision_tree = MLDecisionTreeClassifier::train(train_ref, target_column)?;
        let random_forest = MLRandomForestClassifier::train(train_ref, target_column)?;
        let logistic = MLLogisticRegressionClassifier::train(train_ref, target_column)?;

        // 4. Evaluate each on the validation split
        //    Use the known class list from the full dataset for consistent indexing
        let n_classes = all_classes.len();

        // Extract validation targets using the full class list
        let val_col = val_ref.column(target_column).unwrap();
        let val_labels: Vec<String> = match val_col {
            Column::String(values) => values.clone(),
            Column::Int64(values) => values.iter().map(|v| v.to_string()).collect(),
            Column::Float64(values) => values.iter().map(|v| v.to_string()).collect(),
            Column::Categorical { values, categories } => {
                values.iter().map(|&idx| categories[idx].clone()).collect()
            }
        };
        let val_targets: Vec<usize> = val_labels
            .iter()
            .map(|label| all_classes.iter().position(|c| c == label).unwrap_or(0))
            .collect();

        let evaluate = |predictions: &[String]| -> ClassificationMetrics {
            let pred_indices: Vec<usize> = predictions
                .iter()
                .map(|p| all_classes.iter().position(|c| c == p).unwrap_or(0))
                .collect();
            ClassificationMetrics::compute(&val_targets, &pred_indices, n_classes)
        };

        let boosted_preds = boosted.predict(val_ref)?;
        let dt_preds = decision_tree.predict(val_ref)?;
        let rf_preds = random_forest.predict(val_ref)?;
        let lr_preds = logistic.predict(val_ref)?;

        let boosted_metrics = evaluate(&boosted_preds);
        let dt_metrics = evaluate(&dt_preds);
        let rf_metrics = evaluate(&rf_preds);
        let lr_metrics = evaluate(&lr_preds);

        // 5. Store all metrics for comparison
        let comparison_metrics = vec![
            (ClassifierVariant::BoostedTree, boosted_metrics.clone()),
            (ClassifierVariant::DecisionTree, dt_metrics.clone()),
            (ClassifierVariant::RandomForest, rf_metrics.clone()),
            (ClassifierVariant::LogisticRegression, lr_metrics.clone()),
        ];

        // 6. Select variant with highest validation accuracy
        let accuracies = [
            (ClassifierVariant::BoostedTree, boosted_metrics.accuracy),
            (ClassifierVariant::DecisionTree, dt_metrics.accuracy),
            (ClassifierVariant::RandomForest, rf_metrics.accuracy),
            (ClassifierVariant::LogisticRegression, lr_metrics.accuracy),
        ];

        let (best_variant, _) = accuracies
            .iter()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap();

        let (selected, selected_variant) = match best_variant {
            ClassifierVariant::BoostedTree => {
                (SelectedClassifier::BoostedTree(boosted), ClassifierVariant::BoostedTree)
            }
            ClassifierVariant::DecisionTree => {
                (SelectedClassifier::DecisionTree(decision_tree), ClassifierVariant::DecisionTree)
            }
            ClassifierVariant::RandomForest => {
                (SelectedClassifier::RandomForest(random_forest), ClassifierVariant::RandomForest)
            }
            ClassifierVariant::LogisticRegression => {
                (SelectedClassifier::LogisticRegression(logistic), ClassifierVariant::LogisticRegression)
            }
        };

        Ok(Self {
            selected,
            selected_variant,
            comparison_metrics,
        })
    }

    fn predict(&self, features: &MLDataTable) -> Result<Vec<String>, PhiMlError> {
        self.selected.predict(features)
    }

    fn evaluation_metrics(&self) -> &ClassificationMetrics {
        self.selected.evaluation_metrics()
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use crate::tabular::types::ColumnValue;

    /// Helper to create a simple classification dataset (iris-like).
    fn make_classification_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        // Simple 2-class problem: class "A" has low x1/x2, class "B" has high x1/x2
        let data = vec![
            (1.0, 1.0, "A"), (1.5, 1.2, "A"), (2.0, 1.8, "A"),
            (1.2, 2.0, "A"), (2.0, 2.5, "A"),
            (5.0, 5.0, "B"), (5.5, 5.2, "B"), (6.0, 5.8, "B"),
            (5.2, 6.0, "B"), (6.0, 6.5, "B"),
        ];

        for (x1, x2, label) in data {
            let mut row = HashMap::new();
            row.insert("x1".to_string(), ColumnValue::Float64(x1));
            row.insert("x2".to_string(), ColumnValue::Float64(x2));
            row.insert("label".to_string(), ColumnValue::String(label.to_string()));
            table.append_row(row).unwrap();
        }
        table
    }

    /// Helper to create a 3-class dataset.
    fn make_multiclass_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        let data = vec![
            (1.0, 1.0, "cat"), (1.5, 1.2, "cat"), (2.0, 1.5, "cat"),
            (5.0, 1.0, "dog"), (5.5, 1.2, "dog"), (6.0, 1.5, "dog"),
            (3.0, 5.0, "bird"), (3.5, 5.2, "bird"), (3.0, 5.5, "bird"),
        ];

        for (x1, x2, label) in data {
            let mut row = HashMap::new();
            row.insert("x1".to_string(), ColumnValue::Float64(x1));
            row.insert("x2".to_string(), ColumnValue::Float64(x2));
            row.insert("species".to_string(), ColumnValue::String(label.to_string()));
            table.append_row(row).unwrap();
        }
        table
    }

    /// Helper to create a feature-only table for prediction.
    fn make_prediction_table() -> MLDataTable {
        let mut table = MLDataTable::new();
        let mut row = HashMap::new();
        row.insert("x1".to_string(), ColumnValue::Float64(1.0));
        row.insert("x2".to_string(), ColumnValue::Float64(1.0));
        table.append_row(row).unwrap();
        table
    }

    // ─── Error handling tests ───────────────────────────────────────────

    #[test]
    fn test_missing_target_column_error() {
        let table = make_classification_table();
        let result = MLDecisionTreeClassifier::train(&table, "nonexistent");
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::MissingColumn { column, .. } => {
                assert_eq!(column, "nonexistent");
            }
            other => panic!("Expected MissingColumn, got: {:?}", other),
        }
    }

    #[test]
    fn test_insufficient_classes_error() {
        let mut table = MLDataTable::new();
        // Only one class
        for i in 0..5 {
            let mut row = HashMap::new();
            row.insert("x".to_string(), ColumnValue::Float64(i as f64));
            row.insert("label".to_string(), ColumnValue::String("only_one".to_string()));
            table.append_row(row).unwrap();
        }

        let result = MLDecisionTreeClassifier::train(&table, "label");
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { message, .. } => {
                assert!(message.contains("fewer than 2"));
            }
            other => panic!("Expected InsufficientData, got: {:?}", other),
        }
    }

    #[test]
    fn test_all_classifiers_missing_column() {
        let table = make_classification_table();

        assert!(matches!(
            MLBoostedTreeClassifier::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
        assert!(matches!(
            MLDecisionTreeClassifier::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
        assert!(matches!(
            MLRandomForestClassifier::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
        assert!(matches!(
            MLLogisticRegressionClassifier::train(&table, "missing"),
            Err(PhiMlError::MissingColumn { .. })
        ));
    }

    #[test]
    fn test_all_classifiers_insufficient_classes() {
        let mut table = MLDataTable::new();
        for i in 0..5 {
            let mut row = HashMap::new();
            row.insert("x".to_string(), ColumnValue::Float64(i as f64));
            row.insert("label".to_string(), ColumnValue::String("same".to_string()));
            table.append_row(row).unwrap();
        }

        assert!(matches!(
            MLBoostedTreeClassifier::train(&table, "label"),
            Err(PhiMlError::InsufficientData { .. })
        ));
        assert!(matches!(
            MLDecisionTreeClassifier::train(&table, "label"),
            Err(PhiMlError::InsufficientData { .. })
        ));
        assert!(matches!(
            MLRandomForestClassifier::train(&table, "label"),
            Err(PhiMlError::InsufficientData { .. })
        ));
        assert!(matches!(
            MLLogisticRegressionClassifier::train(&table, "label"),
            Err(PhiMlError::InsufficientData { .. })
        ));
    }

    // ─── Decision tree classifier tests ─────────────────────────────────

    #[test]
    fn test_decision_tree_trains_and_predicts() {
        let table = make_classification_table();
        let model = MLDecisionTreeClassifier::train(&table, "label").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert_eq!(predictions[0], "A");
    }

    #[test]
    fn test_decision_tree_metrics() {
        let table = make_classification_table();
        let model = MLDecisionTreeClassifier::train(&table, "label").unwrap();
        let metrics = model.evaluation_metrics();
        // Should perfectly classify linearly separable data
        assert!(metrics.accuracy >= 0.8, "accuracy: {}", metrics.accuracy);
        assert!(metrics.precision >= 0.0);
        assert!(metrics.recall >= 0.0);
        assert!(metrics.f1_score >= 0.0);
    }

    // ─── Random forest classifier tests ─────────────────────────────────

    #[test]
    fn test_random_forest_trains_and_predicts() {
        let table = make_classification_table();
        let model = MLRandomForestClassifier::train(&table, "label").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert_eq!(predictions[0], "A");
    }

    #[test]
    fn test_random_forest_metrics() {
        let table = make_classification_table();
        let model = MLRandomForestClassifier::train(&table, "label").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.8);
    }

    // ─── Boosted tree classifier tests ──────────────────────────────────

    #[test]
    fn test_boosted_tree_trains_and_predicts() {
        let table = make_classification_table();
        let model = MLBoostedTreeClassifier::train(&table, "label").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert_eq!(predictions[0], "A");
    }

    #[test]
    fn test_boosted_tree_metrics() {
        let table = make_classification_table();
        let model = MLBoostedTreeClassifier::train(&table, "label").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.8, "accuracy: {}", metrics.accuracy);
    }

    // ─── Logistic regression classifier tests ───────────────────────────

    #[test]
    fn test_logistic_regression_trains_and_predicts() {
        let table = make_classification_table();
        let model = MLLogisticRegressionClassifier::train(&table, "label").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert_eq!(predictions[0], "A");
    }

    #[test]
    fn test_logistic_regression_metrics() {
        let table = make_classification_table();
        let model = MLLogisticRegressionClassifier::train(&table, "label").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.8, "accuracy: {}", metrics.accuracy);
    }

    // ─── Multi-class tests ──────────────────────────────────────────────

    #[test]
    fn test_multiclass_decision_tree() {
        let table = make_multiclass_table();
        let model = MLDecisionTreeClassifier::train(&table, "species").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.6, "accuracy: {}", metrics.accuracy);
        // Confusion matrix should be 3x3
        assert_eq!(metrics.confusion_matrix.len(), 3);
        assert_eq!(metrics.confusion_matrix[0].len(), 3);
    }

    #[test]
    fn test_multiclass_logistic_regression() {
        let table = make_multiclass_table();
        let model = MLLogisticRegressionClassifier::train(&table, "species").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.6, "accuracy: {}", metrics.accuracy);
    }

    // ─── Int64 target column test ───────────────────────────────────────

    #[test]
    fn test_int64_target_column_works() {
        let mut table = MLDataTable::new();
        for i in 0..10 {
            let mut row = HashMap::new();
            row.insert("x".to_string(), ColumnValue::Float64(i as f64));
            // Two classes: 0 and 1
            row.insert("label".to_string(), ColumnValue::Int64(if i < 5 { 0 } else { 1 }));
            table.append_row(row).unwrap();
        }

        let model = MLDecisionTreeClassifier::train(&table, "label").unwrap();
        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.8, "accuracy: {}", metrics.accuracy);
    }

    // ─── ClassificationMetrics tests ────────────────────────────────────

    #[test]
    fn test_metrics_perfect_prediction() {
        let actual = vec![0, 1, 0, 1, 0, 1];
        let predicted = vec![0, 1, 0, 1, 0, 1];
        let metrics = ClassificationMetrics::compute(&actual, &predicted, 2);
        assert!((metrics.accuracy - 1.0).abs() < 1e-10);
        assert!((metrics.precision - 1.0).abs() < 1e-10);
        assert!((metrics.recall - 1.0).abs() < 1e-10);
        assert!((metrics.f1_score - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_metrics_empty_data() {
        let metrics = ClassificationMetrics::compute(&[], &[], 0);
        assert_eq!(metrics.accuracy, 0.0);
        assert_eq!(metrics.precision, 0.0);
        assert_eq!(metrics.recall, 0.0);
        assert_eq!(metrics.f1_score, 0.0);
    }

    // ─── MLClassifier (auto-selector) tests ─────────────────────────────

    #[test]
    fn test_ml_classifier_trains_and_predicts() {
        let table = make_classification_table();
        let model = MLClassifier::train(&table, "label").unwrap();

        let pred_table = make_prediction_table();
        let predictions = model.predict(&pred_table).unwrap();
        assert_eq!(predictions.len(), 1);
        assert_eq!(predictions[0], "A");
    }

    #[test]
    fn test_ml_classifier_stores_all_metrics() {
        let table = make_classification_table();
        let model = MLClassifier::train(&table, "label").unwrap();

        let all_metrics = model.all_metrics();
        assert_eq!(all_metrics.len(), 4);

        // Verify all four variants are present
        let variants: Vec<ClassifierVariant> = all_metrics.iter().map(|(v, _)| *v).collect();
        assert!(variants.contains(&ClassifierVariant::BoostedTree));
        assert!(variants.contains(&ClassifierVariant::DecisionTree));
        assert!(variants.contains(&ClassifierVariant::RandomForest));
        assert!(variants.contains(&ClassifierVariant::LogisticRegression));
    }

    #[test]
    fn test_ml_classifier_selects_best_accuracy() {
        let table = make_classification_table();
        let model = MLClassifier::train(&table, "label").unwrap();

        let all_metrics = model.all_metrics();
        let selected = model.selected_variant();

        // The selected variant should have accuracy >= all others
        let selected_accuracy = all_metrics
            .iter()
            .find(|(v, _)| *v == selected)
            .map(|(_, m)| m.accuracy)
            .unwrap();

        for (_, metrics) in all_metrics {
            assert!(
                selected_accuracy >= metrics.accuracy - 1e-10,
                "Selected variant {:?} accuracy {} is not the highest (found {})",
                selected,
                selected_accuracy,
                metrics.accuracy
            );
        }
    }

    #[test]
    fn test_ml_classifier_metrics_in_valid_range() {
        let table = make_classification_table();
        let model = MLClassifier::train(&table, "label").unwrap();

        for (_, metrics) in model.all_metrics() {
            assert!(metrics.accuracy >= 0.0 && metrics.accuracy <= 1.0);
            assert!(metrics.precision >= 0.0 && metrics.precision <= 1.0);
            assert!(metrics.recall >= 0.0 && metrics.recall <= 1.0);
            assert!(metrics.f1_score >= 0.0 && metrics.f1_score <= 1.0);
        }
    }

    #[test]
    fn test_ml_classifier_missing_column_error() {
        let table = make_classification_table();
        let result = MLClassifier::train(&table, "nonexistent");
        assert!(matches!(result, Err(PhiMlError::MissingColumn { .. })));
    }

    #[test]
    fn test_ml_classifier_insufficient_classes_error() {
        let mut table = MLDataTable::new();
        for i in 0..5 {
            let mut row = HashMap::new();
            row.insert("x".to_string(), ColumnValue::Float64(i as f64));
            row.insert("label".to_string(), ColumnValue::String("only_one".to_string()));
            table.append_row(row).unwrap();
        }

        let result = MLClassifier::train(&table, "label");
        assert!(matches!(result, Err(PhiMlError::InsufficientData { .. })));
    }

    #[test]
    fn test_ml_classifier_multiclass() {
        let table = make_multiclass_table();
        let model = MLClassifier::train(&table, "species").unwrap();

        let metrics = model.evaluation_metrics();
        assert!(metrics.accuracy >= 0.0);

        // All four variants should have metrics
        assert_eq!(model.all_metrics().len(), 4);
    }

    #[test]
    fn test_ml_classifier_selected_variant_is_valid() {
        let table = make_classification_table();
        let model = MLClassifier::train(&table, "label").unwrap();

        let selected = model.selected_variant();
        // The selected variant should be one of the four
        assert!(matches!(
            selected,
            ClassifierVariant::BoostedTree
                | ClassifierVariant::DecisionTree
                | ClassifierVariant::RandomForest
                | ClassifierVariant::LogisticRegression
        ));
    }
}
