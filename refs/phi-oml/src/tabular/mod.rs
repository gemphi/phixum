//! Tabular ML task models — columnar data tables, classifiers, and regressors.
//!
//! This module provides high-level turnkey models for structured/tabular data,
//! including `MLDataTable` for columnar storage, classification task models
//! (boosted tree, decision tree, random forest, logistic regression), and
//! regression task models with auto-selection capabilities.

pub mod classifier;
pub mod data_table;
pub mod regressor;
pub mod types;

pub use classifier::{
    ClassificationMetrics, ClassifierTask, ClassifierVariant, MLBoostedTreeClassifier,
    MLClassifier, MLDecisionTreeClassifier, MLLogisticRegressionClassifier,
    MLRandomForestClassifier,
};
pub use data_table::MLDataTable;
pub use regressor::{
    MLBoostedTreeRegressor, MLDecisionTreeRegressor, MLLinearRegressor,
    MLRandomForestRegressor, MLRegressor, RegressionMetrics, RegressorTask,
    RegressorVariantResult,
};
pub use types::{Column, ColumnType, ColumnValue};
