//! phixum-indicators — Real-time technical & volatility indicators for high-frequency options & crypto market making.

pub mod atr;
pub mod bollinger;
pub mod ema;
pub mod rsi;
pub mod sma;
pub mod volatility;

pub use atr::AverageTrueRange;
pub use bollinger::{BollingerBands, BollingerBandsResult};
pub use ema::ExponentialMovingAverage;
pub use rsi::RelativeStrengthIndex;
pub use sma::SimpleMovingAverage;
pub use volatility::{GarmanKlassVolatility, ParkinsonVolatility, RealizedVolatility};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sma_calculation() {
        let mut sma = SimpleMovingAverage::new(3);
        assert_eq!(sma.update(10.0), None);
        assert_eq!(sma.update(20.0), None);
        assert_eq!(sma.update(30.0), Some(20.0));
        assert_eq!(sma.update(40.0), Some(30.0));
    }

    #[test]
    fn test_ema_calculation() {
        let mut ema = ExponentialMovingAverage::new(3);
        assert_eq!(ema.update(10.0), 10.0);
        let next = ema.update(20.0);
        assert!((next - 15.0).abs() < 1e-4);
    }

    #[test]
    fn test_bollinger_bands() {
        let mut bb = BollingerBands::new(5, 2.0);
        for i in 1..=5 {
            bb.update(i as f64 * 10.0);
        }
        let res = bb.value().expect("bollinger bands populated");
        assert_eq!(res.middle, 30.0);
        assert!(res.upper > res.middle);
        assert!(res.lower < res.middle);
    }
}
