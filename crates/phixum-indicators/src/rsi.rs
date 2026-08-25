//! Relative Strength Index (RSI) momentum oscillator.
//!
//! Calculates the velocity and magnitude of directional price movements over an N-period window.

use std::collections::VecDeque;

/// Relative Strength Index (RSI) calculation state.
#[derive(Debug, Clone)]
pub struct RelativeStrengthIndex {
    period: usize,
    prev_price: Option<f64>,
    gains: VecDeque<f64>,
    losses: VecDeque<f64>,
    avg_gain: Option<f64>,
    avg_loss: Option<f64>,
}

impl RelativeStrengthIndex {
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "Period must be > 0");
        Self {
            period,
            prev_price: None,
            gains: VecDeque::with_capacity(period),
            losses: VecDeque::with_capacity(period),
            avg_gain: None,
            avg_loss: None,
        }
    }

    pub fn update(&mut self, price: f64) -> Option<f64> {
        let prev = match self.prev_price {
            Some(p) => p,
            None => {
                self.prev_price = Some(price);
                return None;
            }
        };

        let change = price - prev;
        self.prev_price = Some(price);

        let gain = change.max(0.0);
        let loss = (-change).max(0.0);

        if self.avg_gain.is_none() {
            self.gains.push_back(gain);
            self.losses.push_back(loss);

            if self.gains.len() == self.period {
                let ag = self.gains.iter().sum::<f64>() / self.period as f64;
                let al = self.losses.iter().sum::<f64>() / self.period as f64;
                self.avg_gain = Some(ag);
                self.avg_loss = Some(al);
                return Some(self.calculate_rsi(ag, al));
            }
            None
        } else {
            let ag =
                (self.avg_gain.unwrap() * (self.period as f64 - 1.0) + gain) / self.period as f64;
            let al =
                (self.avg_loss.unwrap() * (self.period as f64 - 1.0) + loss) / self.period as f64;
            self.avg_gain = Some(ag);
            self.avg_loss = Some(al);
            Some(self.calculate_rsi(ag, al))
        }
    }

    fn calculate_rsi(&self, avg_gain: f64, avg_loss: f64) -> f64 {
        if avg_loss == 0.0 {
            if avg_gain == 0.0 {
                50.0
            } else {
                100.0
            }
        } else {
            let rs = avg_gain / avg_loss;
            100.0 - (100.0 / (1.0 + rs))
        }
    }
}
