/// Hedge action selected by the delta hedger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HedgeDecision {
    /// No hedge is required.
    None,
    /// Buy spot/perpetual quantity to increase delta.
    Buy { quantity: f64 },
    /// Sell spot/perpetual quantity to reduce delta.
    Sell { quantity: f64 },
}

/// Maintains portfolio delta within a configured band.
#[derive(Debug, Clone, Copy)]
pub struct DeltaHedger {
    /// Maximum absolute net delta before hedging.
    pub max_delta: f64,
}

impl DeltaHedger {
    /// Creates a delta hedger.
    pub fn new(max_delta: f64) -> Self {
        Self { max_delta }
    }

    /// Selects a hedge decision for the current net delta.
    pub fn decide(&self, net_delta: f64) -> HedgeDecision {
        if net_delta > self.max_delta {
            HedgeDecision::Sell {
                quantity: net_delta - self.max_delta,
            }
        } else if net_delta < -self.max_delta {
            HedgeDecision::Buy {
                quantity: -self.max_delta - net_delta,
            }
        } else {
            HedgeDecision::None
        }
    }
}
