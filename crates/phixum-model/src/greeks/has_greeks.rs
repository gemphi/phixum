//! Trait for types that expose Greek values.
//!
//! This provides uniform access to Greeks across different types
//! (single option results, per-instrument data, portfolio aggregates).

/// Trait for types that expose Greek values.
///
/// This provides uniform access to Greeks across different types
/// (single option results, per-instrument data, portfolio aggregates).
pub trait HasGreeks {
    /// Get the delta of the position/instrument
    fn delta(&self) -> f64;

    /// Get the gamma of the position/instrument
    fn gamma(&self) -> f64;

    /// Get the vega of the position/instrument
    fn vega(&self) -> f64;

    /// Get the theta of the position/instrument
    fn theta(&self) -> f64;

    /// Get the rho of the position/instrument
    fn rho(&self) -> f64;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestGreeks {
        delta: f64,
        gamma: f64,
        vega: f64,
        theta: f64,
        rho: f64,
    }

    impl HasGreeks for TestGreeks {
        fn delta(&self) -> f64 {
            self.delta
        }
        fn gamma(&self) -> f64 {
            self.gamma
        }
        fn vega(&self) -> f64 {
            self.vega
        }
        fn theta(&self) -> f64 {
            self.theta
        }
        fn rho(&self) -> f64 {
            self.rho
        }
    }

    #[test]
    fn test_has_greeks_trait() {
        let greeks = TestGreeks {
            delta: 0.5,
            gamma: 0.01,
            vega: 0.2,
            theta: -0.05,
            rho: 0.1,
        };

        assert_eq!(greeks.delta(), 0.5);
        assert_eq!(greeks.gamma(), 0.01);
        assert_eq!(greeks.vega(), 0.2);
        assert_eq!(greeks.theta(), -0.05);
        assert_eq!(greeks.rho(), 0.1);
    }
}
