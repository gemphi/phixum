use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub};
use std::time::{SystemTime, UNIX_EPOCH};

/// High-resolution nanosecond UNIX timestamp.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct UnixNanoseconds(pub u64);

impl UnixNanoseconds {
    /// Creates a timestamp from raw nanoseconds.
    pub const fn from_nanos(nanos: u64) -> Self {
        Self(nanos)
    }

    /// Captures current system wall-clock time in nanoseconds.
    pub fn now() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self(nanos)
    }

    /// Returns timestamp in seconds.
    pub const fn as_secs(&self) -> u64 {
        self.0 / 1_000_000_000
    }

    /// Returns timestamp in milliseconds.
    pub const fn as_millis(&self) -> u64 {
        self.0 / 1_000_000
    }

    /// Returns raw nanoseconds.
    pub const fn as_nanos(&self) -> u64 {
        self.0
    }
}

impl Add<u64> for UnixNanoseconds {
    type Output = Self;
    fn add(self, rhs: u64) -> Self::Output {
        Self(self.0 + rhs)
    }
}

impl Sub<UnixNanoseconds> for UnixNanoseconds {
    type Output = u64;
    fn sub(self, rhs: UnixNanoseconds) -> Self::Output {
        self.0.saturating_sub(rhs.0)
    }
}
