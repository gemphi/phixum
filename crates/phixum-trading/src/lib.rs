//! phixum-trading - Algorithmic order execution engines (TWAP, VWAP, Iceberg) and high-level Strategy orchestrators.

pub mod algorithms;
pub mod strategy;

pub use algorithms::{ExecutionSlice, IcebergExecutor, TwapExecutor, VwapExecutor};
pub use strategy::{Signal, Strategy, StrategyContext, StrategySignal};

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::{InstrumentId, OrderSide};

    #[test]
    fn test_twap_slicing() {
        let inst = InstrumentId::new("BTC-PERPETUAL".to_string());
        let mut twap = TwapExecutor::new(inst, OrderSide::Buy, 10.0, 5);
        assert_eq!(twap.slices_remaining(), 5);

        let s1 = twap.next_slice(65000.0).expect("slice 1");
        assert_eq!(s1.quantity, 2.0);
        assert_eq!(s1.price, 65000.0);
        assert_eq!(twap.slices_remaining(), 4);
    }

    #[test]
    fn test_iceberg_slicing() {
        let inst = InstrumentId::new("ETH-PERPETUAL".to_string());
        let mut iceberg = IcebergExecutor::new(inst, OrderSide::Sell, 25.0, 10.0, 3500.0);

        let s1 = iceberg.next_visible_slice().expect("slice 1");
        assert_eq!(s1.quantity, 10.0);
        let s2 = iceberg.next_visible_slice().expect("slice 2");
        assert_eq!(s2.quantity, 10.0);
        let s3 = iceberg.next_visible_slice().expect("slice 3");
        assert_eq!(s3.quantity, 5.0);
        assert_eq!(iceberg.next_visible_slice(), None);
    }
}
