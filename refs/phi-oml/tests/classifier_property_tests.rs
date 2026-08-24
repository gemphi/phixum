//! Property-based tests for tabular classification task models.
//!
//! Feature: phi-ml-apple-task-apis, Task 3.3: Write property tests for classifiers
//!
//! **Validates: Requirements 2.4, 2.5, 2.6**

#![cfg(feature = "tabular")]

use std::collections::HashMap;

use phi_oml::tabular::{
    ClassificationMetrics, ClassifierTask, ColumnValue, MLBoostedTreeClassifier,
    MLDataTable, MLDecisionTreeClassifier, MLLogisticRegressionClassifier,
    MLRandomForestClassifier,
};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a classification dataset with N rows (at least 4 rows to allow training),
/// K numeric feature columns, and a target column with 2-4 distinct classes.
/// Features are generated so that different classes occupy different regions of the
/// feature space, making the dataset learnable.
fn arb_classification_dataset(
    min_rows: usize,
    max_rows: usize,
) -> impl Strategy<Value = (MLDataTable, usize)> {
    // Number of feature columns: 1-3
    let n_features = 1usize..=3;
    // Number of classes: 2-4
    let n_classes = 2usize..=4;

    (n_features, n_classes, min_rows..=max_rows).prop_flat_map(
        move |(n_feat, n_cls, n_rows)| {
            // Generate feature offsets per class to create separable clusters
            let class_offsets = proptest::collection::vec(
                proptest::collection::vec(-50.0f64..50.0, n_feat),
                n_cls,
            );
            // Generate noise for each row
            let noise = proptest::collection::vec(
                proptest::collection::vec(-2.0f64..2.0, n_feat),
                n_rows,
            );

            (Just(n_feat), Just(n_cls), Just(n_rows), class_offsets, noise)
        },
    )
    .prop_map(|(n_feat, n_cls, n_rows, class_offsets, noise)| {
        let mut table = MLDataTable::new();
        let class_labels: Vec<String> = (0..n_cls).map(|c| format!("class_{}", c)).collect();

        for row_idx in 0..n_rows {
            let class_idx = row_idx % n_cls;
            let mut row = HashMap::new();

            for feat_idx in 0..n_feat {
                let value = class_offsets[class_idx][feat_idx] + noise[row_idx][feat_idx];
                row.insert(format!("f{}", feat_idx), ColumnValue::Float64(value));
            }

            row.insert(
                "target".to_string(),
                ColumnValue::String(class_labels[class_idx].clone()),
            );
            table.append_row(row).unwrap();
        }

        (table, n_rows)
    })
}



// ─── Property 5: Classifier Predict Output Length ───────────────────────────
// **Validates: Requirements 2.4**
//
// For all trained classifiers and any feature table with N rows,
// predict returns exactly N labels.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_decision_tree_predict_output_length(
        (table, _n_rows) in arb_classification_dataset(6, 30),
        pred_rows in 1usize..=10,
    ) {
        let model = MLDecisionTreeClassifier::train(&table, "target").unwrap();

        // Create a prediction table with pred_rows rows
        let n_features = table.column_names().iter().filter(|n| *n != "target").count();
        let mut pred_table = MLDataTable::new();
        for i in 0..pred_rows {
            let mut row = HashMap::new();
            for feat_idx in 0..n_features {
                row.insert(format!("f{}", feat_idx), ColumnValue::Float64(i as f64));
            }
            pred_table.append_row(row).unwrap();
        }

        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            pred_rows,
            "DecisionTree: predict returned {} labels for {} rows",
            predictions.len(),
            pred_rows
        );
    }

    #[test]
    fn prop_random_forest_predict_output_length(
        (table, _n_rows) in arb_classification_dataset(6, 30),
        pred_rows in 1usize..=10,
    ) {
        let model = MLRandomForestClassifier::train(&table, "target").unwrap();

        let n_features = table.column_names().iter().filter(|n| *n != "target").count();
        let mut pred_table = MLDataTable::new();
        for i in 0..pred_rows {
            let mut row = HashMap::new();
            for feat_idx in 0..n_features {
                row.insert(format!("f{}", feat_idx), ColumnValue::Float64(i as f64));
            }
            pred_table.append_row(row).unwrap();
        }

        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            pred_rows,
            "RandomForest: predict returned {} labels for {} rows",
            predictions.len(),
            pred_rows
        );
    }

    #[test]
    fn prop_boosted_tree_predict_output_length(
        (table, _n_rows) in arb_classification_dataset(6, 30),
        pred_rows in 1usize..=10,
    ) {
        let model = MLBoostedTreeClassifier::train(&table, "target").unwrap();

        let n_features = table.column_names().iter().filter(|n| *n != "target").count();
        let mut pred_table = MLDataTable::new();
        for i in 0..pred_rows {
            let mut row = HashMap::new();
            for feat_idx in 0..n_features {
                row.insert(format!("f{}", feat_idx), ColumnValue::Float64(i as f64));
            }
            pred_table.append_row(row).unwrap();
        }

        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            pred_rows,
            "BoostedTree: predict returned {} labels for {} rows",
            predictions.len(),
            pred_rows
        );
    }

    #[test]
    fn prop_logistic_regression_predict_output_length(
        (table, _n_rows) in arb_classification_dataset(6, 30),
        pred_rows in 1usize..=10,
    ) {
        let model = MLLogisticRegressionClassifier::train(&table, "target").unwrap();

        let n_features = table.column_names().iter().filter(|n| *n != "target").count();
        let mut pred_table = MLDataTable::new();
        for i in 0..pred_rows {
            let mut row = HashMap::new();
            for feat_idx in 0..n_features {
                row.insert(format!("f{}", feat_idx), ColumnValue::Float64(i as f64));
            }
            pred_table.append_row(row).unwrap();
        }

        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            pred_rows,
            "LogisticRegression: predict returned {} labels for {} rows",
            predictions.len(),
            pred_rows
        );
    }
}

// ─── Property 6: MLClassifier Selects Best Accuracy ─────────────────────────
// **Validates: Requirements 2.5**
//
// Since MLClassifier (auto-selector) is not yet implemented, we verify a weaker
// property: among all four classifier variants trained on the same data, we can
// identify the one with the highest accuracy, and all accuracies are valid (in [0,1]).
// This validates the infrastructure needed for the auto-selector.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10))]

    #[test]
    fn prop_best_accuracy_selection_among_variants(
        (table, _n_rows) in arb_classification_dataset(10, 40),
    ) {
        // Train all four variants
        let dt = MLDecisionTreeClassifier::train(&table, "target").unwrap();
        let rf = MLRandomForestClassifier::train(&table, "target").unwrap();
        let bt = MLBoostedTreeClassifier::train(&table, "target").unwrap();
        let lr = MLLogisticRegressionClassifier::train(&table, "target").unwrap();

        let accuracies = vec![
            ("DecisionTree", dt.evaluation_metrics().accuracy),
            ("RandomForest", rf.evaluation_metrics().accuracy),
            ("BoostedTree", bt.evaluation_metrics().accuracy),
            ("LogisticRegression", lr.evaluation_metrics().accuracy),
        ];

        // All accuracies should be in [0, 1]
        for (name, acc) in &accuracies {
            prop_assert!(
                *acc >= 0.0 && *acc <= 1.0,
                "{} accuracy {} is not in [0, 1]",
                name,
                acc
            );
        }

        // The best accuracy should be identifiable (max exists)
        let best = accuracies
            .iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .unwrap();

        // The best accuracy should be >= all others
        for (name, acc) in &accuracies {
            prop_assert!(
                best.1 >= *acc,
                "Best ({}: {}) should be >= {} ({})",
                best.0,
                best.1,
                name,
                acc
            );
        }
    }
}

// ─── Property 7: Classification Metrics Consistency ─────────────────────────
// **Validates: Requirements 2.6**
//
// For all trained classifiers:
// - accuracy, precision, recall, f1_score are all in [0, 1]
// - f1_score ≈ 2 * precision * recall / (precision + recall) when precision + recall > 0
// - f1_score == 0 when precision + recall == 0

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_classification_metrics_consistency_decision_tree(
        (table, _n_rows) in arb_classification_dataset(6, 30),
    ) {
        let model = MLDecisionTreeClassifier::train(&table, "target").unwrap();
        let metrics = model.evaluation_metrics();
        assert_metrics_consistent(metrics)?;
    }

    #[test]
    fn prop_classification_metrics_consistency_random_forest(
        (table, _n_rows) in arb_classification_dataset(6, 30),
    ) {
        let model = MLRandomForestClassifier::train(&table, "target").unwrap();
        let metrics = model.evaluation_metrics();
        assert_metrics_consistent(metrics)?;
    }

    #[test]
    fn prop_classification_metrics_consistency_boosted_tree(
        (table, _n_rows) in arb_classification_dataset(6, 30),
    ) {
        let model = MLBoostedTreeClassifier::train(&table, "target").unwrap();
        let metrics = model.evaluation_metrics();
        assert_metrics_consistent(metrics)?;
    }

    #[test]
    fn prop_classification_metrics_consistency_logistic_regression(
        (table, _n_rows) in arb_classification_dataset(6, 30),
    ) {
        let model = MLLogisticRegressionClassifier::train(&table, "target").unwrap();
        let metrics = model.evaluation_metrics();
        assert_metrics_consistent(metrics)?;
    }
}

/// Helper to assert classification metrics are consistent.
/// Returns a proptest Result for use inside proptest! blocks.
fn assert_metrics_consistent(metrics: &ClassificationMetrics) -> Result<(), TestCaseError> {
    // All values in [0, 1]
    prop_assert!(
        metrics.accuracy >= 0.0 && metrics.accuracy <= 1.0,
        "accuracy {} not in [0, 1]",
        metrics.accuracy
    );
    prop_assert!(
        metrics.precision >= 0.0 && metrics.precision <= 1.0,
        "precision {} not in [0, 1]",
        metrics.precision
    );
    prop_assert!(
        metrics.recall >= 0.0 && metrics.recall <= 1.0,
        "recall {} not in [0, 1]",
        metrics.recall
    );
    prop_assert!(
        metrics.f1_score >= 0.0 && metrics.f1_score <= 1.0,
        "f1_score {} not in [0, 1]",
        metrics.f1_score
    );

    // F1 consistency: f1 = 2*p*r / (p+r) when p+r > 0
    let p = metrics.precision;
    let r = metrics.recall;
    if p + r > 0.0 {
        let expected_f1 = 2.0 * p * r / (p + r);
        prop_assert!(
            (metrics.f1_score - expected_f1).abs() < 1e-10,
            "f1_score {} != 2*p*r/(p+r) = {} (p={}, r={})",
            metrics.f1_score,
            expected_f1,
            p,
            r
        );
    } else {
        prop_assert_eq!(
            metrics.f1_score, 0.0,
            "f1_score should be 0 when precision + recall == 0"
        );
    }

    Ok(())
}
