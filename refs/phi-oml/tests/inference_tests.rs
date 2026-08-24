//! Property-based tests for the Inference Pipeline module.
//!
//! Feature: phi-ml-coreml-parity, Property 1: MLFeatureValue Serialization Round-Trip
//!
//! **Validates: Requirements 1.4, 1.9**

use phi_ml::error::PhiMlError;
use phi_ml::inference::{MLFeatureValue, MLModel, MLPredictionOptions};
use proptest::prelude::*;
use std::collections::HashMap;
use std::path::Path;

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a finite f64 value that round-trips cleanly through JSON.
/// We use the full finite f64 range and verify round-trip in the generator
/// to ensure only values that survive JSON serialization are tested.
fn arb_finite_f64() -> impl Strategy<Value = f64> {
    prop::num::f64::ANY.prop_filter("must round-trip through JSON", |v| {
        if !v.is_finite() {
            return false;
        }
        // Verify this specific f64 value round-trips through JSON text
        let s = serde_json::to_string(v).unwrap();
        let back: f64 = serde_json::from_str(&s).unwrap();
        *v == back
    })
}

/// Generate a finite f32 value that round-trips cleanly through JSON.
/// f32 is serialized as f64 in JSON, so we verify the round-trip:
/// f32 → JSON (as f64 text) → f64 → f32 produces the same bits.
fn arb_finite_f32() -> impl Strategy<Value = f32> {
    prop::num::f32::ANY.prop_filter("must round-trip through JSON", |v| {
        if !v.is_finite() {
            return false;
        }
        // serde serializes f32 as a JSON number; verify round-trip
        let s = serde_json::to_string(v).unwrap();
        let back: f32 = serde_json::from_str(&s).unwrap();
        *v == back
    })
}

/// Generate an arbitrary MLFeatureValue leaf (non-recursive variants).
fn arb_ml_feature_value_leaf() -> impl Strategy<Value = MLFeatureValue> {
    prop_oneof![
        // Double variant with finite f64
        arb_finite_f64().prop_map(MLFeatureValue::Double),
        // Float variant with finite f32
        arb_finite_f32().prop_map(MLFeatureValue::Float),
        // Int variant
        any::<i64>().prop_map(MLFeatureValue::Int),
        // String variant
        ".*".prop_map(|s: String| MLFeatureValue::String(s)),
        // MultiArray variant with bounded data/shape
        (
            prop::collection::vec(arb_finite_f64(), 0..8),
            prop::collection::vec(1..4usize, 1..4),
        )
            .prop_map(|(data, shape)| MLFeatureValue::MultiArray { data, shape }),
        // Image variant with bounded pixel data
        (
            1..16u32,
            1..16u32,
            prop::collection::vec(any::<u8>(), 0..64)
        )
            .prop_map(|(width, height, data)| MLFeatureValue::Image {
                width,
                height,
                data,
            }),
    ]
}

/// Generate an arbitrary MLFeatureValue with bounded recursion depth.
/// At depth 0, only leaf variants are generated.
/// At depth > 0, Dictionary and Sequence variants may contain nested values.
fn arb_ml_feature_value_recursive(depth: u32) -> BoxedStrategy<MLFeatureValue> {
    if depth == 0 {
        arb_ml_feature_value_leaf().boxed()
    } else {
        let leaf = arb_ml_feature_value_leaf();
        let dict = prop::collection::hash_map(
            "[a-z]{1,4}",
            arb_ml_feature_value_recursive(depth - 1),
            0..3,
        )
        .prop_map(MLFeatureValue::Dictionary);
        let seq = prop::collection::vec(arb_ml_feature_value_recursive(depth - 1), 0..3)
            .prop_map(MLFeatureValue::Sequence);

        prop_oneof![
            6 => leaf,
            2 => dict,
            2 => seq,
        ]
        .boxed()
    }
}

/// Top-level generator for MLFeatureValue with max recursion depth of 2.
fn arb_ml_feature_value() -> BoxedStrategy<MLFeatureValue> {
    arb_ml_feature_value_recursive(2)
}

// ─── Property Tests ─────────────────────────────────────────────────────────

// Feature: phi-ml-coreml-parity, Property 1: MLFeatureValue Serialization Round-Trip
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// For any valid MLFeatureValue, serializing to JSON and deserializing back
    /// produces an equivalent value.
    ///
    /// **Validates: Requirements 1.4, 1.9**
    #[test]
    fn prop_ml_feature_value_serialization_round_trip(value in arb_ml_feature_value()) {
        let serialized = serde_json::to_string(&value)
            .expect("MLFeatureValue should serialize to JSON");
        let deserialized: MLFeatureValue = serde_json::from_str(&serialized)
            .expect("MLFeatureValue should deserialize from JSON");
        prop_assert_eq!(&value, &deserialized,
            "Round-trip failed.\nOriginal: {:?}\nSerialized: {}\nDeserialized: {:?}",
            value, serialized, deserialized
        );
    }
}

// ─── Unit Tests: MLModel load/predict error conditions ──────────────────────
// Task 1.3: Write unit tests for MLModel load/predict error conditions
// Requirements: 1.3, 1.5, 1.6, 1.7

// ─── Requirement 1.3: Non-existent path returns PhiMlError::Io ──────────────

/// Loading a model from a non-existent file path should return PhiMlError::Io.
#[test]
fn test_load_nonexistent_path_returns_io_error() {
    let path = Path::new("/nonexistent/path/to/model.onnx");
    let result = MLModel::load(path);

    assert!(result.is_err(), "Loading non-existent path should fail");
    let err = result.unwrap_err();
    match &err {
        PhiMlError::Io { operation, source } => {
            assert_eq!(operation, "MLModel::load");
            assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
        }
        other => panic!("Expected PhiMlError::Io, got: {:?}", other),
    }
}

/// Loading from a relative path that doesn't exist also returns Io error.
#[test]
fn test_load_relative_nonexistent_path_returns_io_error() {
    let path = Path::new("does_not_exist.model");
    let result = MLModel::load(path);

    assert!(result.is_err());
    match result.unwrap_err() {
        PhiMlError::Io { operation, .. } => {
            assert_eq!(operation, "MLModel::load");
        }
        other => panic!("Expected PhiMlError::Io, got: {:?}", other),
    }
}

// ─── Requirement 1.6: Predict on unloaded model returns PhiMlError::Runtime ─

/// Calling predict on an unloaded model (created with new()) should return Runtime error.
#[test]
fn test_predict_on_unloaded_model_returns_runtime_error() {
    let model = MLModel::new();
    let mut inputs = HashMap::new();
    inputs.insert("input".to_string(), MLFeatureValue::Float(1.0));
    let options = MLPredictionOptions::default();

    let result = model.predict(&inputs, &options);

    assert!(result.is_err(), "Predict on unloaded model should fail");
    match result.unwrap_err() {
        PhiMlError::Runtime { operation, cause } => {
            assert_eq!(operation, "MLModel::predict");
            assert!(
                cause.contains("not loaded"),
                "Error cause should mention model not loaded, got: {}",
                cause
            );
        }
        other => panic!("Expected PhiMlError::Runtime, got: {:?}", other),
    }
}

// ─── Requirement 1.7: Predict with empty inputs returns PhiMlError::Config ──

/// Calling predict with an empty HashMap should return Config error.
#[test]
fn test_predict_with_empty_inputs_returns_config_error() {
    // Create a temp file so we can load a model successfully
    let temp_dir = std::env::temp_dir();
    let model_path = temp_dir.join("test_model_empty_inputs.phiml");
    std::fs::write(&model_path, b"dummy model data").expect("Failed to create temp model file");

    let model = MLModel::load(&model_path).expect("Should load from existing file");
    let inputs: HashMap<String, MLFeatureValue> = HashMap::new();
    let options = MLPredictionOptions::default();

    let result = model.predict(&inputs, &options);

    // Clean up
    let _ = std::fs::remove_file(&model_path);

    assert!(result.is_err(), "Predict with empty inputs should fail");
    match result.unwrap_err() {
        PhiMlError::Config { operation, message } => {
            assert_eq!(operation, "MLModel::predict");
            assert!(
                message.contains("input feature"),
                "Error message should mention input feature requirement, got: {}",
                message
            );
        }
        other => panic!("Expected PhiMlError::Config, got: {:?}", other),
    }
}

// ─── Requirement 1.5: Successful predict returns MLPrediction with output keys

/// A loaded model with valid inputs should return an MLPrediction with the "output" key.
#[test]
fn test_successful_predict_returns_prediction_with_output_key() {
    // Create a temp file so we can load a model successfully
    let temp_dir = std::env::temp_dir();
    let model_path = temp_dir.join("test_model_success.phiml");
    std::fs::write(&model_path, b"dummy model data").expect("Failed to create temp model file");

    let model = MLModel::load(&model_path).expect("Should load from existing file");

    let mut inputs = HashMap::new();
    inputs.insert("input".to_string(), MLFeatureValue::Float(42.0));
    let options = MLPredictionOptions::default();

    let result = model.predict(&inputs, &options);

    // Clean up
    let _ = std::fs::remove_file(&model_path);

    assert!(result.is_ok(), "Predict with valid inputs should succeed");
    let prediction = result.unwrap();

    // The model metadata defines output_names as ["output"]
    assert!(
        prediction.outputs.contains_key("output"),
        "Prediction should contain 'output' key, got keys: {:?}",
        prediction.outputs.keys().collect::<Vec<_>>()
    );
}

/// A loaded model should produce output values that are MLFeatureValue variants.
#[test]
fn test_successful_predict_output_values_are_feature_values() {
    let temp_dir = std::env::temp_dir();
    let model_path = temp_dir.join("test_model_values.phiml");
    std::fs::write(&model_path, b"dummy model data").expect("Failed to create temp model file");

    let model = MLModel::load(&model_path).expect("Should load from existing file");

    let mut inputs = HashMap::new();
    inputs.insert("feature_a".to_string(), MLFeatureValue::Double(3.14));
    inputs.insert("feature_b".to_string(), MLFeatureValue::Int(7));
    let options = MLPredictionOptions::default();

    let result = model.predict(&inputs, &options);

    // Clean up
    let _ = std::fs::remove_file(&model_path);

    let prediction = result.expect("Predict should succeed with valid inputs");

    // Verify the output map is non-empty and contains expected key
    assert!(
        !prediction.outputs.is_empty(),
        "Outputs should not be empty"
    );
    assert!(prediction.outputs.contains_key("output"));
}
