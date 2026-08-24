use phixum_core::UnixNanoseconds;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Trait defining time source for live trading and backtesting.
pub trait Clock: Send + Sync {
    fn timestamp_ns(&self) -> UnixNanoseconds;
}

/// Live real-time clock backed by system wall clock.
#[derive(Debug, Default, Clone)]
pub struct LiveClock;

impl Clock for LiveClock {
    fn timestamp_ns(&self) -> UnixNanoseconds {
        UnixNanoseconds::now()
    }
}

/// Deterministic test clock for exact historical replay.
#[derive(Debug, Clone)]
pub struct TestClock {
    current_ns: Arc<AtomicU64>,
}

impl TestClock {
    pub fn new(initial_ns: u64) -> Self {
        Self {
            current_ns: Arc::new(AtomicU64::new(initial_ns)),
        }
    }

    pub fn set_time(&self, time_ns: u64) {
        self.current_ns.store(time_ns, Ordering::SeqCst);
    }

    pub fn step(&self, step_ns: u64) {
        self.current_ns.fetch_add(step_ns, Ordering::SeqCst);
    }
}

impl Clock for TestClock {
    fn timestamp_ns(&self) -> UnixNanoseconds {
        UnixNanoseconds::from_nanos(self.current_ns.load(Ordering::SeqCst))
    }
}
