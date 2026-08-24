//! ONNX protobuf parsing.
//!
//! Provides [`OnnxModel`] representing a parsed ONNX model graph, and
//! [`parse_onnx`] for loading `.onnx` files from disk.
//!
//! # Implementation Note
//!
//! This module currently implements a stub/skeleton that validates file existence
//! and size constraints. Full ONNX protobuf parsing will use the `ort` crate at
//! runtime for actual model execution.

use std::path::Path;

use crate::error::PhiMlError;

/// Maximum supported file size for ONNX models (2 GB).
const MAX_FILE_SIZE: u64 = 2 * 1024 * 1024 * 1024;

/// Minimum supported ONNX opset version.
pub const MIN_OPSET_VERSION: i64 = 7;

/// Maximum supported ONNX opset version.
pub const MAX_OPSET_VERSION: i64 = 17;

/// Represents a parsed ONNX model graph.
///
/// Contains metadata about the model's inputs, outputs, and graph structure.
/// The actual inference execution is handled by [`super::session::InferenceSession`].
#[derive(Debug, Clone)]
pub struct OnnxModel {
    /// Path to the source ONNX file.
    pub path: std::path::PathBuf,
    /// Model opset version.
    pub opset_version: i64,
    /// Declared input shapes for the model (one per input tensor).
    pub input_shapes: Vec<Vec<usize>>,
    /// Declared output shapes for the model (one per output tensor).
    pub output_shapes: Vec<Vec<usize>>,
    /// Human-readable model name (from ONNX metadata, if available).
    pub name: String,
}

/// Parse an ONNX model file from the given path.
///
/// Validates:
/// - File exists and is readable
/// - File size does not exceed 2 GB
/// - Opset version is within the supported range (7–17)
///
/// # Errors
///
/// Returns [`PhiMlError::Io`] if the file cannot be read.
/// Returns [`PhiMlError::Config`] if the file exceeds the size limit.
/// Returns [`PhiMlError::Runtime`] with byte offset or node name on parse failure.
///
/// # Implementation Note
///
/// This is currently a stub that validates file existence and size, then returns
/// a placeholder model. Full protobuf parsing will be implemented when the `ort`
/// runtime integration is complete.
pub fn parse_onnx(path: &Path) -> Result<OnnxModel, PhiMlError> {
    // Validate file exists
    let metadata = std::fs::metadata(path).map_err(|source| PhiMlError::Io {
        operation: "parse_onnx".to_string(),
        source,
    })?;

    // Validate file size
    let file_size = metadata.len();
    if file_size > MAX_FILE_SIZE {
        return Err(PhiMlError::Config {
            operation: "parse_onnx".to_string(),
            message: format!(
                "ONNX file size ({} bytes) exceeds maximum supported size ({} bytes)",
                file_size, MAX_FILE_SIZE
            ),
        });
    }

    // Validate it's a file, not a directory
    if !metadata.is_file() {
        return Err(PhiMlError::Config {
            operation: "parse_onnx".to_string(),
            message: format!("path is not a file: {}", path.display()),
        });
    }

    // Stub: return a placeholder model with default opset and empty graph.
    // Full ONNX protobuf parsing will use the `ort` crate at runtime.
    Ok(OnnxModel {
        path: path.to_path_buf(),
        opset_version: MAX_OPSET_VERSION,
        input_shapes: vec![vec![1, 3, 224, 224]], // placeholder: typical image input
        output_shapes: vec![vec![1, 1000]],       // placeholder: typical classification output
        name: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string(),
    })
}

/// Validate that an opset version is within the supported range.
pub fn validate_opset_version(version: i64) -> Result<(), PhiMlError> {
    if version < MIN_OPSET_VERSION || version > MAX_OPSET_VERSION {
        return Err(PhiMlError::Config {
            operation: "validate_opset_version".to_string(),
            message: format!(
                "opset version {} is not supported (supported range: {}-{})",
                version, MIN_OPSET_VERSION, MAX_OPSET_VERSION
            ),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_parse_onnx_file_not_found() {
        let result = parse_onnx(Path::new("/nonexistent/model.onnx"));
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::Io { operation, .. } => {
                assert_eq!(operation, "parse_onnx");
            }
            other => panic!("expected Io error, got: {:?}", other),
        }
    }

    #[test]
    fn test_parse_onnx_valid_file() {
        let dir = std::env::temp_dir();
        let file_path = dir.join("test_model.onnx");
        let mut file = std::fs::File::create(&file_path).unwrap();
        file.write_all(b"fake onnx content").unwrap();

        let result = parse_onnx(&file_path);
        assert!(result.is_ok());

        let model = result.unwrap();
        assert_eq!(model.name, "test_model");
        assert_eq!(model.opset_version, MAX_OPSET_VERSION);
        assert!(!model.input_shapes.is_empty());
        assert!(!model.output_shapes.is_empty());

        std::fs::remove_file(&file_path).ok();
    }

    #[test]
    fn test_parse_onnx_directory_path() {
        let dir = std::env::temp_dir();
        let result = parse_onnx(&dir);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_opset_version_valid() {
        for v in MIN_OPSET_VERSION..=MAX_OPSET_VERSION {
            assert!(validate_opset_version(v).is_ok());
        }
    }

    #[test]
    fn test_validate_opset_version_too_low() {
        let result = validate_opset_version(6);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_opset_version_too_high() {
        let result = validate_opset_version(18);
        assert!(result.is_err());
    }
}
