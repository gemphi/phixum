//! Versioned binary serialization format for PhiFly engine state.
//!
//! ## Binary Format Layout
//!
//! ```text
//! ┌──────────────────────────────────────┐
//! │ Magic bytes: "PHML" (4 bytes)        │
//! │ Format version: u32 (4 bytes)        │
//! │ Payload length: u64 (8 bytes)        │
//! │ Payload (JSON-encoded state)         │
//! │ CRC32 checksum: u32 (4 bytes)        │
//! └──────────────────────────────────────┘
//! ```
//!
//! The format uses a fixed 16-byte header followed by a variable-length payload
//! and a 4-byte CRC32 checksum for data integrity verification.

use serde::{Deserialize, Serialize};

use crate::error::PhiMlError;

/// Magic bytes identifying the PhiFly binary format.
pub const MAGIC_BYTES: &[u8; 4] = b"PHML";

/// Current format version.
pub const FORMAT_VERSION: u32 = 1;

/// Maximum supported file size (2 GB).
pub const MAX_FILE_SIZE: u64 = 2 * 1024 * 1024 * 1024;

/// Header size in bytes: 4 (magic) + 4 (version) + 8 (payload length).
pub const HEADER_SIZE: usize = 16;

/// CRC32 checksum size in bytes.
pub const CHECKSUM_SIZE: usize = 4;

/// Serializable representation of PhiFly engine state.
///
/// Captures the essential state needed to restore a PhiFly engine:
/// phiton phases, gemgum configuration, and flow field dimensions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhiFlyState {
    /// Phiton phase pairs (chi, cha) from the state history.
    pub phiton_phases: Vec<(f64, f64)>,
    /// Gemgum temporal decay factor.
    pub gemgum_temporal_decay: f32,
    /// Gemgum per-element weights.
    pub gemgum_weights: Vec<f32>,
    /// Flow field width.
    pub flow_field_width: usize,
    /// Flow field height.
    pub flow_field_height: usize,
    /// Engine resolution (width, height).
    pub resolution: (usize, usize),
    /// Phiton capacity.
    pub phiton_capacity: usize,
}

/// Compute CRC32 checksum using the ISO-HDLC polynomial (0xEDB88320).
///
/// This is a standard CRC-32 implementation using a lookup table
/// for the reflected polynomial.
pub fn crc32(data: &[u8]) -> u32 {
    // Build lookup table for the reflected polynomial
    let table: [u32; 256] = {
        let mut table = [0u32; 256];
        let mut i = 0u32;
        while i < 256 {
            let mut crc = i;
            let mut j = 0;
            while j < 8 {
                if crc & 1 != 0 {
                    crc = (crc >> 1) ^ 0xEDB88320;
                } else {
                    crc >>= 1;
                }
                j += 1;
            }
            table[i as usize] = crc;
            i += 1;
        }
        table
    };

    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        let index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ table[index];
    }
    !crc
}

/// Serialize a `PhiFlyState` to the versioned binary format.
///
/// The output contains:
/// - 4-byte magic ("PHML")
/// - 4-byte format version (little-endian u32)
/// - 8-byte payload length (little-endian u64)
/// - Variable-length JSON payload
/// - 4-byte CRC32 checksum of the payload (little-endian u32)
///
/// # Errors
///
/// Returns `PhiMlError::Serialization` if JSON encoding fails or the
/// resulting binary exceeds the 2 GB maximum file size.
pub fn serialize_binary(state: &PhiFlyState) -> Result<Vec<u8>, PhiMlError> {
    // Serialize the state to JSON for the payload
    let payload = serde_json::to_vec(state).map_err(|e| PhiMlError::Serialization {
        operation: "serialize_binary".to_string(),
        message: format!("Failed to encode payload: {}", e),
    })?;

    let payload_len = payload.len() as u64;
    let total_size = HEADER_SIZE as u64 + payload_len + CHECKSUM_SIZE as u64;

    if total_size > MAX_FILE_SIZE {
        return Err(PhiMlError::Serialization {
            operation: "serialize_binary".to_string(),
            message: format!(
                "Serialized size {} bytes exceeds maximum supported size of {} bytes",
                total_size, MAX_FILE_SIZE
            ),
        });
    }

    // Compute CRC32 of the payload
    let checksum = crc32(&payload);

    // Build the binary output
    let mut output = Vec::with_capacity(total_size as usize);

    // Magic bytes
    output.extend_from_slice(MAGIC_BYTES);
    // Format version (little-endian)
    output.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    // Payload length (little-endian)
    output.extend_from_slice(&payload_len.to_le_bytes());
    // Payload
    output.extend_from_slice(&payload);
    // CRC32 checksum (little-endian)
    output.extend_from_slice(&checksum.to_le_bytes());

    Ok(output)
}

/// Deserialize a `PhiFlyState` from the versioned binary format.
///
/// Performs the following validations in order:
/// 1. Size check: data must be at least header + checksum size, and not exceed 2 GB
/// 2. Magic byte check: first 4 bytes must be "PHML"
/// 3. Version check: format version must be 1
/// 4. Payload length consistency: declared payload length must match available data
/// 5. CRC32 checksum validation: computed checksum must match stored checksum
/// 6. Payload deserialization: JSON payload must decode to a valid `PhiFlyState`
///
/// # Errors
///
/// Returns `PhiMlError::Serialization` with a message indicating which
/// specific validation failed:
/// - "Invalid magic bytes" — magic bytes don't match "PHML"
/// - "Unsupported format version" — version is not 1
/// - "Checksum mismatch" — CRC32 doesn't match
/// - "File exceeds maximum supported size" — data exceeds 2 GB
pub fn deserialize_binary(data: &[u8]) -> Result<PhiFlyState, PhiMlError> {
    let data_len = data.len() as u64;

    // Check maximum file size
    if data_len > MAX_FILE_SIZE {
        return Err(PhiMlError::Serialization {
            operation: "deserialize_binary".to_string(),
            message: format!(
                "File exceeds maximum supported size of {} bytes (got {} bytes)",
                MAX_FILE_SIZE, data_len
            ),
        });
    }

    // Check minimum size (header + checksum)
    let min_size = HEADER_SIZE + CHECKSUM_SIZE;
    if data.len() < min_size {
        return Err(PhiMlError::Serialization {
            operation: "deserialize_binary".to_string(),
            message: format!(
                "Data too small: expected at least {} bytes, got {}",
                min_size,
                data.len()
            ),
        });
    }

    // Validate magic bytes
    let magic = &data[0..4];
    if magic != MAGIC_BYTES {
        return Err(PhiMlError::Serialization {
            operation: "deserialize_binary".to_string(),
            message: format!(
                "Invalid magic bytes: expected {:?}, got {:?}",
                MAGIC_BYTES, magic
            ),
        });
    }

    // Validate format version
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    if version != FORMAT_VERSION {
        return Err(PhiMlError::Serialization {
            operation: "deserialize_binary".to_string(),
            message: format!(
                "Unsupported format version: expected {}, got {}",
                FORMAT_VERSION, version
            ),
        });
    }

    // Read payload length
    let payload_len = u64::from_le_bytes([
        data[8], data[9], data[10], data[11], data[12], data[13], data[14], data[15],
    ]) as usize;

    // Validate payload length consistency
    let expected_total = HEADER_SIZE + payload_len + CHECKSUM_SIZE;
    if data.len() != expected_total {
        return Err(PhiMlError::Serialization {
            operation: "deserialize_binary".to_string(),
            message: format!(
                "Payload length mismatch: header declares {} bytes payload, but data has {} bytes total (expected {})",
                payload_len,
                data.len(),
                expected_total
            ),
        });
    }

    // Extract payload and stored checksum
    let payload = &data[HEADER_SIZE..HEADER_SIZE + payload_len];
    let checksum_offset = HEADER_SIZE + payload_len;
    let stored_checksum = u32::from_le_bytes([
        data[checksum_offset],
        data[checksum_offset + 1],
        data[checksum_offset + 2],
        data[checksum_offset + 3],
    ]);

    // Validate CRC32 checksum
    let computed_checksum = crc32(payload);
    if computed_checksum != stored_checksum {
        return Err(PhiMlError::Serialization {
            operation: "deserialize_binary".to_string(),
            message: format!(
                "Checksum mismatch: expected 0x{:08X}, got 0x{:08X}",
                stored_checksum, computed_checksum
            ),
        });
    }

    // Deserialize payload
    serde_json::from_slice(payload).map_err(|e| PhiMlError::Serialization {
        operation: "deserialize_binary".to_string(),
        message: format!("Failed to decode payload: {}", e),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc32_empty() {
        // CRC32 of empty data should be 0x00000000
        assert_eq!(crc32(b""), 0x00000000);
    }

    #[test]
    fn test_crc32_known_value() {
        // CRC32 of "123456789" is 0xCBF43926 (standard test vector)
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
    }

    #[test]
    fn test_serialize_binary_header() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0)],
            gemgum_temporal_decay: 0.1,
            gemgum_weights: vec![1.0],
            flow_field_width: 4,
            flow_field_height: 4,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let data = serialize_binary(&state).unwrap();

        // Check magic bytes
        assert_eq!(&data[0..4], b"PHML");
        // Check version
        let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        assert_eq!(version, 1);
        // Check payload length
        let payload_len = u64::from_le_bytes([
            data[8], data[9], data[10], data[11], data[12], data[13], data[14], data[15],
        ]);
        assert_eq!(
            payload_len as usize,
            data.len() - HEADER_SIZE - CHECKSUM_SIZE
        );
    }

    #[test]
    fn test_serialize_binary_checksum_valid() {
        let state = PhiFlyState {
            phiton_phases: vec![(0.5, 0.3)],
            gemgum_temporal_decay: 0.2,
            gemgum_weights: vec![1.0, 0.9],
            flow_field_width: 8,
            flow_field_height: 8,
            resolution: (128, 128),
            phiton_capacity: 32,
        };

        let data = serialize_binary(&state).unwrap();

        // Extract payload
        let payload_len = u64::from_le_bytes([
            data[8], data[9], data[10], data[11], data[12], data[13], data[14], data[15],
        ]) as usize;
        let payload = &data[HEADER_SIZE..HEADER_SIZE + payload_len];

        // Extract stored checksum
        let checksum_offset = HEADER_SIZE + payload_len;
        let stored_checksum = u32::from_le_bytes([
            data[checksum_offset],
            data[checksum_offset + 1],
            data[checksum_offset + 2],
            data[checksum_offset + 3],
        ]);

        // Verify checksum matches
        assert_eq!(crc32(payload), stored_checksum);
    }

    #[test]
    fn test_binary_round_trip() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)],
            gemgum_temporal_decay: 0.15,
            gemgum_weights: vec![1.0, 0.9, 0.8, 0.7],
            flow_field_width: 32,
            flow_field_height: 32,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let data = serialize_binary(&state).unwrap();
        let restored = deserialize_binary(&data).unwrap();

        assert_eq!(state, restored);
    }

    #[test]
    fn test_deserialize_invalid_magic() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0)],
            gemgum_temporal_decay: 0.1,
            gemgum_weights: vec![1.0],
            flow_field_width: 4,
            flow_field_height: 4,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let mut data = serialize_binary(&state).unwrap();
        // Corrupt magic bytes
        data[0] = b'X';
        data[1] = b'Y';

        let result = deserialize_binary(&data);
        assert!(result.is_err());
        if let Err(PhiMlError::Serialization { message, .. }) = result {
            assert!(message.contains("Invalid magic bytes"));
        }
    }

    #[test]
    fn test_deserialize_invalid_version() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0)],
            gemgum_temporal_decay: 0.1,
            gemgum_weights: vec![1.0],
            flow_field_width: 4,
            flow_field_height: 4,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let mut data = serialize_binary(&state).unwrap();
        // Set version to 99
        let bad_version: u32 = 99;
        data[4..8].copy_from_slice(&bad_version.to_le_bytes());

        let result = deserialize_binary(&data);
        assert!(result.is_err());
        if let Err(PhiMlError::Serialization { message, .. }) = result {
            assert!(message.contains("Unsupported format version"));
            assert!(message.contains("99"));
        }
    }

    #[test]
    fn test_deserialize_invalid_checksum() {
        let state = PhiFlyState {
            phiton_phases: vec![(1.0, 2.0)],
            gemgum_temporal_decay: 0.1,
            gemgum_weights: vec![1.0],
            flow_field_width: 4,
            flow_field_height: 4,
            resolution: (256, 256),
            phiton_capacity: 64,
        };

        let mut data = serialize_binary(&state).unwrap();
        // Corrupt the last 4 bytes (checksum)
        let len = data.len();
        data[len - 1] ^= 0xFF;

        let result = deserialize_binary(&data);
        assert!(result.is_err());
        if let Err(PhiMlError::Serialization { message, .. }) = result {
            assert!(message.contains("Checksum mismatch"));
        }
    }

    #[test]
    fn test_deserialize_too_small() {
        let data = vec![0u8; 10]; // Less than minimum header + checksum
        let result = deserialize_binary(&data);
        assert!(result.is_err());
        if let Err(PhiMlError::Serialization { message, .. }) = result {
            assert!(message.contains("too small"));
        }
    }
}
