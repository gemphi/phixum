use serde::{Deserialize, Serialize};

/// Local write-ahead log record used when database writes fail.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalRecord {
    /// Record kind, such as `fill` or `portfolio_greeks`.
    pub kind: String,
    /// Serialized JSON payload.
    pub payload_json: String,
}

/// In-memory WAL buffer used by tests and fallback paths.
#[derive(Debug, Default, Clone)]
pub struct WalBuffer {
    records: Vec<WalRecord>,
}

impl WalBuffer {
    /// Appends a record.
    pub fn append(&mut self, record: WalRecord) {
        self.records.push(record);
    }

    /// Returns all buffered records.
    pub fn records(&self) -> &[WalRecord] {
        &self.records
    }

    /// Clears the buffer after successful replay.
    pub fn clear(&mut self) {
        self.records.clear();
    }
}
