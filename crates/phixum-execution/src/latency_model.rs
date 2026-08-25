//! Latency modeling for sandbox execution.

use std::time::Duration;

/// Trait for latency models used by sandbox execution.
pub trait LatencyModel: std::fmt::Debug + Send + Sync {
    /// Get the latency for inserting an order.
    fn get_insert_latency(&self) -> Duration;

    /// Get the latency for updating an order.
    fn get_update_latency(&self) -> Duration;

    /// Get the latency for deleting an order.
    fn get_delete_latency(&self) -> Duration;

    /// Get the latency for matching trades.
    fn get_match_latency(&self) -> Duration;

    /// Get the latency for market data updates.
    fn get_market_data_latency(&self) -> Duration;
}

/// Static latency model with fixed delays per operation.
#[derive(Debug, Clone)]
pub struct StaticLatencyModel {
    /// Base latency applied to all operations.
    pub base_latency_nanos: u64,
    /// Insert operation latency.
    pub insert_latency_nanos: u64,
    /// Update operation latency.
    pub update_latency_nanos: u64,
    /// Delete operation latency.
    pub delete_latency_nanos: u64,
    /// Match operation latency.
    pub match_latency_nanos: u64,
    /// Market data latency.
    pub market_data_latency_nanos: u64,
}

impl StaticLatencyModel {
    /// Create a static latency model with defaults derived from a base latency.
    pub fn new(base_latency_nanos: u64) -> Self {
        Self {
            base_latency_nanos,
            insert_latency_nanos: base_latency_nanos + 200_000,
            update_latency_nanos: base_latency_nanos + 150_000,
            delete_latency_nanos: base_latency_nanos + 100_000,
            match_latency_nanos: base_latency_nanos + 50_000,
            market_data_latency_nanos: base_latency_nanos + 10_000,
        }
    }

    /// Create a zero-latency model for deterministic tests.
    pub fn zero() -> Self {
        Self::with_custom_latencies(0, 0, 0, 0, 0, 0)
    }

    /// Create a realistic fixed-latency sandbox model.
    pub fn realistic() -> Self {
        Self::with_custom_latencies(500_000, 800_000, 650_000, 600_000, 550_000, 510_000)
    }

    /// Create a latency model with explicit operation latencies.
    pub fn with_custom_latencies(
        base_latency_nanos: u64,
        insert_latency_nanos: u64,
        update_latency_nanos: u64,
        delete_latency_nanos: u64,
        match_latency_nanos: u64,
        market_data_latency_nanos: u64,
    ) -> Self {
        Self {
            base_latency_nanos,
            insert_latency_nanos,
            update_latency_nanos,
            delete_latency_nanos,
            match_latency_nanos,
            market_data_latency_nanos,
        }
    }
}

impl LatencyModel for StaticLatencyModel {
    fn get_insert_latency(&self) -> Duration {
        Duration::from_nanos(self.insert_latency_nanos)
    }

    fn get_update_latency(&self) -> Duration {
        Duration::from_nanos(self.update_latency_nanos)
    }

    fn get_delete_latency(&self) -> Duration {
        Duration::from_nanos(self.delete_latency_nanos)
    }

    fn get_match_latency(&self) -> Duration {
        Duration::from_nanos(self.match_latency_nanos)
    }

    fn get_market_data_latency(&self) -> Duration {
        Duration::from_nanos(self.market_data_latency_nanos)
    }
}
