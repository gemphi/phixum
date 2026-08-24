//! JSON serialization for PhiFly engine state.
//!
//! Provides RFC 8259-compliant JSON output with field names matching
//! the `PhiFlyState` struct field names. Uses `serde_json` for
//! serialization and deserialization.

use super::binary::PhiFlyState;
use crate::error::PhiMlError;

/// Serialize a `PhiFlyState` to a JSON string.
///
/// Produces valid RFC 8259 JSON with field names matching the struct fields:
/// - `phiton_phases`: array of `[chi, cha]` pairs
/// - `gemgum_temporal_decay`: f32 value
/// - `gemgum_weights`: array of f32 values
/// - `flow_field_width`: integer
/// - `flow_field_height`: integer
/// - `resolution`: `[width, height]` pair
/// - `phiton_capacity`: integer
///
/// # Errors
///
/// Returns `PhiMlError::Serialization` if JSON encoding fails.
pub fn serialize_json(state: &PhiFlyState) -> Result<String, PhiMlError> {
    serde_json::to_string(state).map_err(|e| PhiMlError::Serialization {
        operation: "serialize_json".to_string(),
        message: format!("Failed to serialize state to JSON: {}", e),
    })
}

/// Serialize a `PhiFlyState` to a pretty-printed JSON string.
///
/// Same as [`serialize_json`] but with indentation for readability.
///
/// # Errors
///
/// Returns `PhiMlError::Serialization` if JSON encoding fails.
pub fn serialize_json_pretty(state: &PhiFlyState) -> Result<String, PhiMlError> {
    serde_json::to_string_pretty(state).map_err(|e| PhiMlError::Serialization {
        operation: "serialize_json_pretty".to_string(),
        message: format!("Failed to serialize state to JSON: {}", e),
    })
}

/// Deserialize a `PhiFlyState` from a JSON string.
///
/// Accepts any valid JSON that matches the `PhiFlyState` schema.
///
/// # Errors
///
/// Returns `PhiMlError::Serialization` if the JSON is malformed or
/// does not match the expected schema.
pub fn deserialize_json(json: &str) -> Result<PhiFlyState, PhiMlError> {
    serde_json::from_str(json).map_err(|e| PhiMlError::Serialization {
        operation: "deserialize_json".to_string(),
        message: format!("Failed to deserialize state from JSON: {}", e),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_round_trip() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0), (3.0, 4.0)],
            gemgum_temporal_decay: 0.1,
            gemgum_weights: vec![1.0, 0.9, 0.8],
            flow_field_width: 16,
            flow_field_height: 16,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let json = serialize_json(&state).unwrap();
        let restored = deserialize_json(&json).unwrap();

        assert_eq!(state, restored);
    }

    #[test]
    fn test_json_field_names() {
        let state = PhiFlyState {
            phiton_phases: vec![(0.5, 0.3)],
            gemgum_temporal_decay: 0.2,
            gemgum_weights: vec![1.0],
            flow_field_width: 4,
            flow_field_height: 4,
            resolution: (128, 128),
            phiton_capacity: 32,
        };

        let json = serialize_json(&state).unwrap();

        // Verify field names are present in the JSON output
        assert!(json.contains("\"phiton_phases\""));
        assert!(json.contains("\"gemgum_temporal_decay\""));
        assert!(json.contains("\"gemgum_weights\""));
        assert!(json.contains("\"flow_field_width\""));
        assert!(json.contains("\"flow_field_height\""));
        assert!(json.contains("\"resolution\""));
        assert!(json.contains("\"phiton_capacity\""));
    }

    #[test]
    fn test_json_valid_rfc8259() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0)],
            gemgum_temporal_decay: 0.1,
            gemgum_weights: vec![1.0],
            flow_field_width: 4,
            flow_field_height: 4,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let json = serialize_json(&state).unwrap();

        // Verify it's valid JSON by parsing it back
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(value.is_object());
    }

    #[test]
    fn test_deserialize_invalid_json() {
        let result = deserialize_json("not valid json");
        assert!(result.is_err());
        if let Err(PhiMlError::Serialization { operation, .. }) = result {
            assert_eq!(operation, "deserialize_json");
        }
    }

    #[test]
    fn test_deserialize_missing_field() {
        let json = r#"{"phiton_phases": []}"#;
        let result = deserialize_json(json);
        assert!(result.is_err());
    }
}
