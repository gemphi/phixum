//! phixum-common — High-performance clocks (live & simulated test clock), circular ring buffers, and deterministic ID generators.

pub mod clock;
pub mod buffer;
pub mod id;

pub use clock::{Clock, LiveClock, TestClock};
pub use buffer::RingBuffer;
pub use id::IdGenerator;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_test_clock_stepping() {
        let clock = TestClock::new(1000);
        assert_eq!(clock.timestamp_ns().as_nanos(), 1000);
        clock.step(500);
        assert_eq!(clock.timestamp_ns().as_nanos(), 1500);
    }

    #[test]
    fn test_ring_buffer_operations() {
        let mut ring = RingBuffer::<u32>::new(3);
        assert!(ring.is_empty());
        ring.push(10);
        ring.push(20);
        ring.push(30);
        assert!(ring.is_full());
        assert_eq!(ring.pop(), Some(10));
        ring.push(40);
        assert_eq!(ring.pop(), Some(20));
    }
}
