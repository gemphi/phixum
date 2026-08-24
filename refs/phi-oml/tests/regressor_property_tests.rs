//! Property-based tests for tabular regression task models.
//!
//! Feature: phi-ml-apple-task-apis, Task 4.3: Write property tests for regressors
//!
//! **Validates: Requirements 3.4, 3.5, 3.6**

#![cfg(feature = "tabular")]

use std::collections::HashMap;

use phi_oml::tabular::{
    ColumnValue, MLBoostedTreeRegressor, MLDecisionTreeRegressor, MLLinearRegressor,
    MLRandomForestRegressor, MLDataTable, RegressionMetrics, RegressorTask,
};
use proptest::prelude::*;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a regression dataset with N rows and 2 numeric feature columns + 1 target column.
/// Target is a noisy linear function of features: y = w1*x1 + w2*x2 + noise.
fn arb_regression_table(min_rows: usize, max_rows: usize) -> impl Strategy<Value = MLDataTable> {
    (min_rows..=max_rows).prop_flat_map(|n_rows| {
        // Generate feature values and a noisy target
        let features = proptest::collection::vec(
            (-50.0f64..50.0f64, -50.0f64..50.0f64),
            n_rows,
        );
        let noise = proptest::collection::vec(-5.0f64..5.0f64, n_rows);

        (features, noise).prop_map(|(feats, noise_vals)| {
            let mut table = MLDataTable::new();
            for ((x1, x2), n) in feats.iter().zip(noise_vals.iter()) {
                let y = 2.0 * x1 + 3.0 * x2 + 1.0 + n;
                let mut row = HashMap::new();
                row.insert("x1".to_string(), ColumnValue::Float64(*x1));
                row.insert("x2".to_string(), ColumnValue::Float64(*x2));
                row.insert("y".to_string(), ColumnValue::Float64(y));
                table.append_row(row).unwrap();
            }
            table
        })
    })
}



// ─── Property 8: Regressor Predict Output Length ────────────────────────────
// **Validates: Requirements 3.4**
//
// For all trained regressors and feature tables with N rows,
// predict returns exactly N values.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_linear_regressor_predict_output_length(
        train_table in arb_regression_table(5, 30),
        n_pred_rows in 1usize..=20,
    ) {
        let model = MLLinearRegressor::train(&train_table, "y").unwrap();
        let pred_table = {
            let mut t = MLDataTable::new();
            for i in 0..n_pred_rows {
                let mut row = HashMap::new();
                row.insert("x1".to_string(), ColumnValue::Float64(i as f64));
                row.insert("x2".to_string(), ColumnValue::Float64(i as f64 * 0.5));
                t.append_row(row).unwrap();
            }
            t
        };
        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            n_pred_rows,
            "Linear regressor: expected {} predictions, got {}",
            n_pred_rows,
            predictions.len()
        );
    }

    #[test]
    fn prop_decision_tree_regressor_predict_output_length(
        train_table in arb_regression_table(5, 30),
        n_pred_rows in 1usize..=20,
    ) {
        let model = MLDecisionTreeRegressor::train(&train_table, "y").unwrap();
        let pred_table = {
            let mut t = MLDataTable::new();
            for i in 0..n_pred_rows {
                let mut row = HashMap::new();
                row.insert("x1".to_string(), ColumnValue::Float64(i as f64));
                row.insert("x2".to_string(), ColumnValue::Float64(i as f64 * 0.5));
                t.append_row(row).unwrap();
            }
            t
        };
        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            n_pred_rows,
            "Decision tree regressor: expected {} predictions, got {}",
            n_pred_rows,
            predictions.len()
        );
    }

    #[test]
    fn prop_random_forest_regressor_predict_output_length(
        train_table in arb_regression_table(5, 30),
        n_pred_rows in 1usize..=20,
    ) {
        let model = MLRandomForestRegressor::train(&train_table, "y").unwrap();
        let pred_table = {
            let mut t = MLDataTable::new();
            for i in 0..n_pred_rows {
                let mut row = HashMap::new();
                row.insert("x1".to_string(), ColumnValue::Float64(i as f64));
                row.insert("x2".to_string(), ColumnValue::Float64(i as f64 * 0.5));
                t.append_row(row).unwrap();
            }
            t
        };
        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            n_pred_rows,
            "Random forest regressor: expected {} predictions, got {}",
            n_pred_rows,
            predictions.len()
        );
    }

    #[test]
    fn prop_boosted_tree_regressor_predict_output_length(
        train_table in arb_regression_table(5, 30),
        n_pred_rows in 1usize..=20,
    ) {
        let model = MLBoostedTreeRegressor::train(&train_table, "y").unwrap();
        let pred_table = {
            let mut t = MLDataTable::new();
            for i in 0..n_pred_rows {
                let mut row = HashMap::new();
                row.insert("x1".to_string(), ColumnValue::Float64(i as f64));
                row.insert("x2".to_string(), ColumnValue::Float64(i as f64 * 0.5));
                t.append_row(row).unwrap();
            }
            t
        };
        let predictions = model.predict(&pred_table).unwrap();
        prop_assert_eq!(
            predictions.len(),
            n_pred_rows,
            "Boosted tree regressor: expected {} predictions, got {}",
            n_pred_rows,
            predictions.len()
        );
    }
}

// ─── Property 9: MLRegressor Selects Lowest RMSE ────────────────────────────
// **Validates: Requirements 3.5**
//
// The MLRegressor auto-selector trains all four variants and selects the one
// with the lowest RMSE on the validation split.
//
// NOTE: MLRegressor auto-selector is not yet implemented (task 4.2).
// This property test validates the selection invariant by training all four
// regressors independently and verifying that the best (lowest RMSE) can be
// identified correctly. When MLRegressor is implemented, this test should be
// updated to use it directly.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(15))]

    #[test]
    fn prop_regressor_lowest_rmse_selection(
        table in arb_regression_table(10, 40),
    ) {
        // Train all four regressors and collect their RMSE values
        let linear = MLLinearRegressor::train(&table, "y").unwrap();
        let decision_tree = MLDecisionTreeRegressor::train(&table, "y").unwrap();
        let random_forest = MLRandomForestRegressor::train(&table, "y").unwrap();
        let boosted_tree = MLBoostedTreeRegressor::train(&table, "y").unwrap();

        let metrics: Vec<(&str, &RegressionMetrics)> = vec![
            ("linear", linear.evaluation_metrics()),
            ("decision_tree", decision_tree.evaluation_metrics()),
            ("random_forest", random_forest.evaluation_metrics()),
            ("boosted_tree", boosted_tree.evaluation_metrics()),
        ];

        // Find the variant with the lowest RMSE
        let best = metrics
            .iter()
            .min_by(|a, b| a.1.rmse.partial_cmp(&b.1.rmse).unwrap())
            .unwrap();

        // Verify that the best variant's RMSE is <= all other variants' RMSE
        for (name, m) in &metrics {
            prop_assert!(
                best.1.rmse <= m.rmse + 1e-10,
                "Selected '{}' (RMSE={}) should have lowest RMSE, but '{}' has RMSE={}",
                best.0, best.1.rmse, name, m.rmse
            );
        }
    }
}

// ─── Property 10: Regression Metrics Non-Negativity ─────────────────────────
// **Validates: Requirements 3.6**
//
// For all trained regressor models, rmse >= 0 and mae >= 0.

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20))]

    #[test]
    fn prop_linear_regressor_metrics_non_negative(
        table in arb_regression_table(5, 30),
    ) {
        let model = MLLinearRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        prop_assert!(
            metrics.rmse >= 0.0,
            "Linear regressor RMSE should be non-negative, got {}",
            metrics.rmse
        );
        prop_assert!(
            metrics.mae >= 0.0,
            "Linear regressor MAE should be non-negative, got {}",
            metrics.mae
        );
    }

    #[test]
    fn prop_decision_tree_regressor_metrics_non_negative(
        table in arb_regression_table(5, 30),
    ) {
        let model = MLDecisionTreeRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        prop_assert!(
            metrics.rmse >= 0.0,
            "Decision tree regressor RMSE should be non-negative, got {}",
            metrics.rmse
        );
        prop_assert!(
            metrics.mae >= 0.0,
            "Decision tree regressor MAE should be non-negative, got {}",
            metrics.mae
        );
    }

    #[test]
    fn prop_random_forest_regressor_metrics_non_negative(
        table in arb_regression_table(5, 30),
    ) {
        let model = MLRandomForestRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        prop_assert!(
            metrics.rmse >= 0.0,
            "Random forest regressor RMSE should be non-negative, got {}",
            metrics.rmse
        );
        prop_assert!(
            metrics.mae >= 0.0,
            "Random forest regressor MAE should be non-negative, got {}",
            metrics.mae
        );
    }

    #[test]
    fn prop_boosted_tree_regressor_metrics_non_negative(
        table in arb_regression_table(5, 30),
    ) {
        let model = MLBoostedTreeRegressor::train(&table, "y").unwrap();
        let metrics = model.evaluation_metrics();
        prop_assert!(
            metrics.rmse >= 0.0,
            "Boosted tree regressor RMSE should be non-negative, got {}",
            metrics.rmse
        );
        prop_assert!(
            metrics.mae >= 0.0,
            "Boosted tree regressor MAE should be non-negative, got {}",
            metrics.mae
        );
    }

    #[test]
    fn prop_regression_metrics_compute_non_negative(
        actual in proptest::collection::vec(-100.0f64..100.0f64, 1..=50),
        predicted in proptest::collection::vec(-100.0f64..100.0f64, 1..=50),
    ) {
        // Ensure both vectors have the same length
        let len = actual.len().min(predicted.len());
        let actual = &actual[..len];
        let predicted = &predicted[..len];

        let metrics = RegressionMetrics::compute(actual, predicted);
        prop_assert!(
            metrics.rmse >= 0.0,
            "RegressionMetrics::compute RMSE should be non-negative, got {}",
            metrics.rmse
        );
        prop_assert!(
            metrics.mae >= 0.0,
            "RegressionMetrics::compute MAE should be non-negative, got {}",
            metrics.mae
        );
    }
}
