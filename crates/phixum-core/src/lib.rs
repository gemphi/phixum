//! phixum-core — Core data primitives, fixed-precision quantities, high-res nanosecond time, and component lifecycle traits.

pub mod component;
pub mod currency;
pub mod quantity;
pub mod time;

pub use component::{Component, ComponentId, ComponentState, Lifecycle};
pub use currency::{Currency, Money};
pub use quantity::{Price, Quantity};
pub use time::UnixNanoseconds;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nanosecond_time() {
        let t = UnixNanoseconds::from_nanos(1_000_000_000);
        assert_eq!(t.as_secs(), 1);
        assert_eq!(t.as_millis(), 1_000);
    }

    #[test]
    fn test_price_quantity_multiplication() {
        let p = Price::from_f64(65_000.50, 2);
        let q = Quantity::from_f64(2.5, 4);
        let notional = p.multiply_qty(q);
        assert!((notional.as_f64() - 162_501.25).abs() < 1e-4);
    }
}
