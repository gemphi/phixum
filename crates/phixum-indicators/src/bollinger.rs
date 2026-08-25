//! Bollinger Bands volatility envelope indicator.
//!
//! Evaluates the N-period Simple Moving Average and constructs upper/lower confidence
//! bands shifted by `num_std` standard deviations.

use std::collections::VecDeque;

/// Result structure for Bollinger Bands evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BollingerBandsResult {
    /// Upper band: `middle + num_std * std_dev`
    pub upper: f64,
    /// Middle band: N-period SMA
    pub middle: f64,
    /// Lower band: `middle - num_std * std_dev`
    pub lower: f64,
    /// Relative bandwidth: `(upper - lower) / middle`
    pub bandwidth: f64,
}

/// Bollinger Bands calculation state.
#[derive(Debug, Clone)]
pub struct BollingerBands {
    period: usize,
    num_std: f64,
    window: VecDeque<f64>,
}

impl BollingerBands {
    pub fn new(period: usize, num_std: f64) -> Self {
        assert!(period > 1, "Period must be > 1");
        Self {
            period,
            num_std,
            window: VecDeque::with_capacity(period),
        }
    }

    pub fn update(&mut self, price: f64) -> Option<BollingerBandsResult> {
        self.window.push_back(price);
        if self.window.len() > self.period {
            self.window.pop_front();
        }

        self.value()
    }

    pub fn value(&self) -> Option<BollingerBandsResult> {
        if self.window.len() < self.period {
            return None;
        }

        let mean = self.window.iter().sum::<f64>() / self.period as f64;
        let variance =
            self.window.iter().map(|p| (p - mean).powi(2)).sum::<f64>() / self.period as f64;
        let std_dev = variance.sqrt();

        let upper = mean + self.num_std * std_dev;
        let lower = mean - self.num_std * std_dev;
        let bandwidth = if mean > 0.0 {
            (upper - lower) / mean
        } else {
            0.0
        };

        Some(BollingerBandsResult {
            upper,
            middle: mean,
            lower,
            bandwidth,
        })
    }
}
