//! Integration tests for feature flag compilation.
//!
//! Validates that the phi-ml crate compiles correctly under various feature flag
//! configurations and that expected types are accessible when their corresponding
//! feature flags are enabled.
//!
//! **Validates: Requirements 23.2, 23.7**
//!
//! These tests use conditional compilation (`#[cfg(feature = "...")]`) to verify
//! type availability. The actual compilation verification for individual feature
//! flags is done via `cargo check` commands with specific feature combinations.

// ─── Core-only compilation (no task flags) ──────────────────────────────────
// Validates: Requirement 23.2
//
// The crate must compile with no task flags enabled. Core types like PhiMlError
// and inference types are always available regardless of feature flags.

/// Verifies that core types are always accessible regardless of feature flags.
#[test]
fn test_core_types_always_available() {
    // PhiMlError is always available
    let _err: phi_oml::PhiMlError = phi_oml::PhiMlError::Runtime {
        operation: "test".to_string(),
        cause: "test".to_string(),
    };

    // Inference types are always available
    let _opts = phi_oml::MLPredictionOptions::default();
}

// ─── Tabular feature flag ───────────────────────────────────────────────────

/// Verifies that tabular types are accessible when the `tabular` feature is enabled.
#[cfg(feature = "tabular")]
#[test]
fn test_tabular_feature_exports_expected_types() {
    // MLDataTable - columnar data container
    let table = phi_oml::MLDataTable::new();
    assert_eq!(table.row_count(), 0);

    // ClassifierTask trait and implementations
    fn _assert_classifier_trait_exists<T: phi_oml::ClassifierTask>() {}

    // Verify classifier structs exist
    let _: fn() -> Option<phi_oml::MLClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLBoostedTreeClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLDecisionTreeClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLRandomForestClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLLogisticRegressionClassifier> = || None;

    // RegressorTask trait and implementations
    fn _assert_regressor_trait_exists<T: phi_oml::RegressorTask>() {}

    // Verify regressor structs exist
    let _: fn() -> Option<phi_oml::MLRegressor> = || None;
    let _: fn() -> Option<phi_oml::MLBoostedTreeRegressor> = || None;
    let _: fn() -> Option<phi_oml::MLDecisionTreeRegressor> = || None;
    let _: fn() -> Option<phi_oml::MLRandomForestRegressor> = || None;
    let _: fn() -> Option<phi_oml::MLLinearRegressor> = || None;

    // Metrics types
    let _: fn() -> Option<phi_oml::ClassificationMetrics> = || None;
    let _: fn() -> Option<phi_oml::RegressionMetrics> = || None;

    // Column types
    let _col_type = phi_oml::ColumnType::Float64;
    let _col = phi_oml::Column::Float64(vec![1.0]);
    let _val = phi_oml::ColumnValue::Float64(1.0);
}

/// Verifies that pipeline types are accessible when `tabular` is enabled.
#[cfg(feature = "tabular")]
#[test]
fn test_tabular_enables_pipeline_types() {
    // TransformerProtocol and EstimatorProtocol traits
    fn _assert_transformer<T: phi_oml::TransformerProtocol>() {}
    fn _assert_estimator<T: phi_oml::EstimatorProtocol>() {}

    // Adaptor type
    let _: fn() -> Option<phi_oml::Adaptor<i32, f64>> = || None;
}

// ─── Vision feature flag ────────────────────────────────────────────────────

/// Verifies that vision types are accessible when the `vision` feature is enabled.
#[cfg(feature = "vision")]
#[test]
fn test_vision_feature_exports_expected_types() {
    // VNRequest trait and VNRequestHandler
    fn _assert_vn_request<T: phi_oml::VNRequest>() {}

    // VNRequestHandler exists (requires a Tensor to construct)
    let _: fn() -> Option<phi_oml::VNRequestHandler> = || None;

    // VNObservation and ObservationPayload
    let _: fn() -> Option<phi_oml::VNObservation> = || None;
    let _: fn() -> Option<phi_oml::ObservationPayload> = || None;

    // Vision task models
    let _: fn() -> Option<phi_oml::MLImageClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLObjectDetector> = || None;
    let _: fn() -> Option<phi_oml::MLStyleTransfer> = || None;

    // Configuration types
    let _config = phi_oml::ImageClassifierConfig {
        max_iterations: 100,
        batch_size: 32,
        validation_split: 0.2,
        augmentation: phi_oml::AugmentationOptions::default(),
    };

    let _style_config = phi_oml::StyleTransferConfig {
        style_weight: 1e6,
        content_weight: 1.0,
        iterations: 300,
        learning_rate: 0.01,
    };

    // Geometry types
    let _bbox = phi_oml::BoundingBox {
        x: 0.5,
        y: 0.5,
        width: 0.2,
        height: 0.3,
    };

    let _landmark = phi_oml::LandmarkPoint {
        x: 0.1,
        y: 0.2,
        z: Some(0.3),
    };

    // Enums
    let _symbology = phi_oml::BarcodeSymbology::QR;
    let _level = phi_oml::RecognitionLevel::Accurate;
    let _quality = phi_oml::QualityLevel::Balanced;

    // ImageFeaturePrint
    let _: fn() -> Option<phi_oml::ImageFeaturePrint> = || None;
}

/// Verifies that pipeline/augmentation types are accessible when `vision` is enabled.
#[cfg(feature = "vision")]
#[test]
fn test_vision_enables_pipeline_and_augmentation() {
    // AugmentationPipeline and AugmentTransform
    let _: fn() -> Option<phi_oml::AugmentationPipeline> = || None;

    // AugmentTransform variants
    let _transform = phi_oml::AugmentTransform::RandomHorizontalFlip { probability: 0.5 };
}

// ─── NLP feature flag ───────────────────────────────────────────────────────

/// Verifies that NLP types are accessible when the `nlp` feature is enabled.
#[cfg(feature = "nlp")]
#[test]
fn test_nlp_feature_exports_expected_types() {
    // MLTextClassifier
    let _: fn() -> Option<phi_oml::MLTextClassifier> = || None;

    // MLWordTagger
    let _: fn() -> Option<phi_oml::MLWordTagger> = || None;

    // MLWordEmbedding
    let _: fn() -> Option<phi_oml::MLWordEmbedding> = || None;

    // MLGazetteer
    let _: fn() -> Option<phi_oml::MLGazetteer> = || None;
}

// ─── Audio feature flag ─────────────────────────────────────────────────────

/// Verifies that audio types are accessible when the `audio` feature is enabled.
#[cfg(feature = "audio")]
#[test]
fn test_audio_feature_exports_expected_types() {
    // MLSoundClassifier and config
    let _: fn() -> Option<phi_oml::MLSoundClassifier> = || None;
    let _config = phi_oml::SoundClassifierConfig {
        sample_rate: 16000,
        n_mels: 128,
        hop_length: 512,
        window_size: 1024,
    };

    // MLActivityClassifier and config
    let _: fn() -> Option<phi_oml::MLActivityClassifier> = || None;
    let _config = phi_oml::ActivityClassifierConfig {
        window_size: 100,
        prediction_window: 50,
        num_channels: 6,
    };

    // MLHandPoseClassifier
    let _: fn() -> Option<phi_oml::MLHandPoseClassifier> = || None;

    // MLActionClassifier
    let _: fn() -> Option<phi_oml::MLActionClassifier> = || None;

    // MLHandActionClassifier
    let _: fn() -> Option<phi_oml::MLHandActionClassifier> = || None;

    // AudioFeaturePrint
    let _: fn() -> Option<phi_oml::AudioFeaturePrint> = || None;
}

// ─── Recommender feature flag ───────────────────────────────────────────────

/// Verifies that recommender types are accessible when the `recommender` feature is enabled.
#[cfg(feature = "recommender")]
#[test]
fn test_recommender_feature_exports_expected_types() {
    // MLRecommender
    let _: fn() -> Option<phi_oml::MLRecommender> = || None;

    // RecommenderConfig with defaults
    let config = phi_oml::RecommenderConfig::default();
    assert_eq!(config.latent_factors, 50);
    assert_eq!(config.iterations, 100);
}

// ─── all-tasks meta-feature ─────────────────────────────────────────────────
// Validates: Requirement 23.7

/// Verifies that `all-tasks` enables all domain modules simultaneously.
/// This test only compiles when all task features are enabled.
#[cfg(all(
    feature = "tabular",
    feature = "vision",
    feature = "nlp",
    feature = "audio",
    feature = "recommender"
))]
#[test]
fn test_all_tasks_enables_all_modules() {
    // Tabular types
    let _table = phi_oml::MLDataTable::new();
    fn _check_classifier<T: phi_oml::ClassifierTask>() {}
    fn _check_regressor<T: phi_oml::RegressorTask>() {}

    // Vision types
    fn _check_vn_request<T: phi_oml::VNRequest>() {}
    let _bbox = phi_oml::BoundingBox {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    };

    // NLP types
    let _: fn() -> Option<phi_oml::MLTextClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLWordEmbedding> = || None;

    // Audio types
    let _: fn() -> Option<phi_oml::MLSoundClassifier> = || None;
    let _: fn() -> Option<phi_oml::MLActivityClassifier> = || None;

    // Recommender types
    let _: fn() -> Option<phi_oml::MLRecommender> = || None;

    // Pipeline types (enabled by tabular/vision/audio)
    fn _check_transformer<T: phi_oml::TransformerProtocol>() {}
    fn _check_estimator<T: phi_oml::EstimatorProtocol>() {}
}

/// Verifies that cross-module types work together when all features are enabled.
#[cfg(all(
    feature = "tabular",
    feature = "vision",
    feature = "nlp",
    feature = "audio",
    feature = "recommender"
))]
#[test]
fn test_all_tasks_cross_module_integration() {
    use std::collections::HashMap;

    // Create an MLDataTable (tabular) and verify it can be used with recommender
    let mut table = phi_oml::MLDataTable::new();
    let mut row = HashMap::new();
    row.insert(
        "user_id".to_string(),
        phi_oml::ColumnValue::String("u1".to_string()),
    );
    row.insert(
        "item_id".to_string(),
        phi_oml::ColumnValue::String("i1".to_string()),
    );
    table.append_row(row).unwrap();
    assert_eq!(table.row_count(), 1);

    // Vision geometry types are available alongside tabular types
    let _bbox = phi_oml::BoundingBox {
        x: 0.5,
        y: 0.5,
        width: 0.1,
        height: 0.1,
    };

    // LandmarkPoint used by both vision and audio (hand pose)
    let _landmark = phi_oml::LandmarkPoint {
        x: 0.0,
        y: 0.0,
        z: None,
    };
}
