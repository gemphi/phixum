//! Serialization module for PhiFly engine state.
//!
//! Provides versioned binary and JSON serialization formats for
//! checkpointing and sharing PhiFly engine state.
//!
//! ## Binary Format
//!
//! The binary format includes magic bytes, format version, payload length,
//! JSON-encoded payload, and a CRC32 checksum for data integrity.
//! See [`binary`] module for format details.
//!
//! ## JSON Format
//!
//! The JSON format produces RFC 8259-compliant output with field names
//! matching the struct field names. See [`json`] module for details.
//!
//! ## Usage
//!
//! ```rust
//! use phi_ml::serialization::{serialize_binary, deserialize_binary, serialize_json, deserialize_json, PhiFlyState};
//!
//! let state = PhiFlyState {
//!     phiton_phases: vec![(1.0, 2.0)],
//!     gemgum_temporal_decay: 0.1,
//!     gemgum_weights: vec![1.0],
//!     flow_field_width: 256,
//!     flow_field_height: 256,
//!     resolution: (256, 256),
//!     phiton_capacity: 64,
//! };
//!
//! // Binary round-trip
//! let bytes = serialize_binary(&state).unwrap();
//! let restored = deserialize_binary(&bytes).unwrap();
//! assert_eq!(state, restored);
//!
//! // JSON round-trip
//! let json = serialize_json(&state).unwrap();
//! let restored = deserialize_json(&json).unwrap();
//! assert_eq!(state, restored);
//! ```

pub mod binary;
pub mod json;

// Re-export primary types and functions for convenience.
pub use binary::{
    crc32, deserialize_binary, serialize_binary, PhiFlyState, CHECKSUM_SIZE, FORMAT_VERSION,
    HEADER_SIZE, MAGIC_BYTES, MAX_FILE_SIZE,
};
pub use json::{deserialize_json, serialize_json, serialize_json_pretty};
