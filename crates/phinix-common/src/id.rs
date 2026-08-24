use std::sync::atomic::{AtomicU64, Ordering};
use uuid::Uuid;

/// Deterministic ID generator supporting monotonic sequence and UUIDv4 generation.
#[derive(Debug, Default)]
pub struct IdGenerator {
    seq: AtomicU64,
}

impl IdGenerator {
    pub fn new() -> Self {
        Self {
            seq: AtomicU64::new(1),
        }
    }

    /// Generates next monotonic sequence number.
    pub fn next_sequence(&self) -> u64 {
        self.seq.fetch_add(1, Ordering::SeqCst)
    }

    /// Generates a client order id with prefix.
    pub fn next_client_order_id(&self, prefix: &str) -> String {
        format!("{}-{}", prefix, self.next_sequence())
    }

    /// Generates a random UUID string.
    pub fn next_uuid() -> String {
        Uuid::new_v4().to_string()
    }
}
