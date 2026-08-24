//! Unified error types for the phi-ml crate.
//!
//! All fallible operations return `Result<T, PhiMlError>`. The error hierarchy uses
//! `thiserror` for derive macros and structured error messages.

/// Unified error type for all phi-ml operations.
///
/// Each variant carries an `operation` field identifying which logical operation
/// failed, plus a descriptive message or source error for diagnostics.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PhiMlError {
    /// Invalid builder parameters or out-of-range configuration values.
    #[error("Configuration error: {operation} — {message}")]
    Config {
        /// The operation that encountered the configuration issue.
        operation: String,
        /// A human-readable description of what went wrong.
        message: String,
    },

    /// Runtime failures such as GPU device loss or compute timeout.
    #[error("Runtime error: {operation} — {cause}")]
    Runtime {
        /// The operation that failed at runtime.
        operation: String,
        /// A human-readable description of the failure cause.
        cause: String,
    },

    /// I/O failures such as file-not-found or permission denied.
    #[error("I/O error: {operation} — {source}")]
    Io {
        /// The operation that encountered the I/O error.
        operation: String,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// Serialization failures such as corrupt files, version mismatch, or checksum errors.
    #[error("Serialization error: {operation} — {message}")]
    Serialization {
        /// The operation that failed during serialization/deserialization.
        operation: String,
        /// A human-readable description of the serialization failure.
        message: String,
    },

    /// Compute failures such as shader compilation errors or buffer overflows.
    #[error("Compute error: {operation} — {message}")]
    Compute {
        /// The operation that failed during compute dispatch.
        operation: String,
        /// A human-readable description of the compute failure.
        message: String,
    },

    /// Data type mismatch when appending rows or validating column types.
    #[error("Type mismatch: column '{column}' expected {expected}, got {actual}")]
    TypeMismatch {
        /// The column name where the type mismatch occurred.
        column: String,
        /// The expected column type description.
        expected: String,
        /// The actual value type description.
        actual: String,
    },

    /// A required column is missing from the data table.
    #[error("Missing column: '{column}' not found in {operation}")]
    MissingColumn {
        /// The operation that required the column.
        operation: String,
        /// The name of the missing column.
        column: String,
    },

    /// Training data does not meet minimum requirements (e.g., insufficient classes).
    #[error("Insufficient data: {operation} — {message}")]
    InsufficientData {
        /// The operation that requires more data.
        operation: String,
        /// A human-readable description of what is insufficient.
        message: String,
    },

    /// Input dimensions or shape do not meet requirements.
    #[error("Invalid dimensions: {operation} — {message}")]
    InvalidDimensions {
        /// The operation that encountered the dimension issue.
        operation: String,
        /// A human-readable description of the dimension constraint violation.
        message: String,
    },

    /// Shape mismatch between tensors or data structures.
    #[error("Shape mismatch: {operation} — {message}")]
    ShapeMismatch {
        /// The operation that encountered the shape mismatch.
        operation: String,
        /// A human-readable description of the expected vs actual shapes.
        message: String,
    },

    /// GPU device or pipeline errors (adapter not found, shader compilation, etc.).
    #[error("GPU error: {message}")]
    GpuError {
        /// A human-readable description of the GPU failure.
        message: String,
    },
}

// ─── From conversions for common error sources ──────────────────────────────

impl From<std::io::Error> for PhiMlError {
    fn from(source: std::io::Error) -> Self {
        PhiMlError::Io {
            operation: "unknown".to_string(),
            source,
        }
    }
}

impl From<serde_json::Error> for PhiMlError {
    fn from(err: serde_json::Error) -> Self {
        PhiMlError::Serialization {
            operation: "JSON serialization".to_string(),
            message: err.to_string(),
        }
    }
}

impl From<bincode::Error> for PhiMlError {
    fn from(err: bincode::Error) -> Self {
        PhiMlError::Serialization {
            operation: "binary serialization".to_string(),
            message: err.to_string(),
        }
    }
}

/// Convenience type alias for results using `PhiMlError`.
pub type PhiMlResult<T> = Result<T, PhiMlError>;
