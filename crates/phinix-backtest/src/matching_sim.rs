use serde::{Deserialize, Serialize};

/// Simulated trade fill details.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SimulatedMatch {
    pub price: f64,
    pub quantity: f64,
}

/// Latency model for simulating round-trip queue time.
#[derive(Debug, Clone, Copy)]
pub struct LatencyModel {
    pub fixed_nanos: u64,
}

impl LatencyModel {
    pub fn fixed_nanos(nanos: u64) -> Self {
        Self { fixed_nanos: nanos }
    }
}

/// Slippage model adjusting simulated execution price.
#[derive(Debug, Clone, Copy)]
pub struct SlippageModel {
    pub bps: f64,
}

impl SlippageModel {
    pub fn fixed_bps(bps: f64) -> Self {
        Self { bps }
    }

    pub fn apply(&self, price: f64, is_buy: bool) -> f64 {
        let slip = price * (self.bps / 10_000.0);
        if is_buy {
            price + slip
        } else {
            price - slip
        }
    }
}
