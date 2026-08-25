//! Quantitative Volatility Estimators.
//!
//! Provides Realized Log-Return Volatility, Parkinson High-Low Volatility,
//! and Garman-Klass OHLC Volatility with configurable annualization factors.

use std::collections::VecDeque;

/// Realized historical volatility estimator from log-returns.
#[derive(Debug, Clone)]
pub struct RealizedVolatility {
    period: usize,
    prices: VecDeque<f64>,
    annualization_factor: f64,
}

impl RealizedVolatility {
    pub fn new(period: usize, annualization_factor: f64) -> Self {
        assert!(period > 1, "Period must be > 1");
        Self {
            period,
            prices: VecDeque::with_capacity(period + 1),
            annualization_factor,
        }
    }

    pub fn update(&mut self, price: f64) -> Option<f64> {
        self.prices.push_back(price);
        if self.prices.len() > self.period + 1 {
            self.prices.pop_front();
        }

        if self.prices.len() == self.period + 1 {
            let mut returns = Vec::with_capacity(self.period);
            for i in 1..self.prices.len() {
                let r = (self.prices[i] / self.prices[i - 1]).ln();
                returns.push(r);
            }

            let mean = returns.iter().sum::<f64>() / returns.len() as f64;
            let variance = returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>()
                / (returns.len() - 1) as f64;
            Some(variance.sqrt() * self.annualization_factor.sqrt())
        } else {
            None
        }
    }
}

/// High-low Parkinson volatility estimator.
#[derive(Debug, Clone)]
pub struct ParkinsonVolatility {
    annualization_factor: f64,
}

impl ParkinsonVolatility {
    pub fn new(annualization_factor: f64) -> Self {
        Self {
            annualization_factor,
        }
    }

    pub fn compute(&self, highs: &[f64], lows: &[f64]) -> Option<f64> {
        let n = highs.len();
        if n == 0 || highs.len() != lows.len() {
            return None;
        }

        let mut sum = 0.0;
        for i in 0..n {
            if lows[i] <= 0.0 || highs[i] < lows[i] {
                return None;
            }
            let log_hl = (highs[i] / lows[i]).ln();
            sum += log_hl * log_hl;
        }

        let factor = 1.0 / (4.0 * (2.0f64.ln()) * n as f64);
        let vol = (factor * sum).sqrt() * self.annualization_factor.sqrt();
        Some(vol)
    }
}

/// Garman-Klass volatility estimator using OHLC.
#[derive(Debug, Clone)]
pub struct GarmanKlassVolatility {
    annualization_factor: f64,
}

impl GarmanKlassVolatility {
    pub fn new(annualization_factor: f64) -> Self {
        Self {
            annualization_factor,
        }
    }

    pub fn compute(
        &self,
        opens: &[f64],
        highs: &[f64],
        lows: &[f64],
        closes: &[f64],
    ) -> Option<f64> {
        let n = opens.len();
        if n == 0 || n != highs.len() || n != lows.len() || n != closes.len() {
            return None;
        }

        let mut sum = 0.0;
        for i in 0..n {
            let log_hl = (highs[i] / lows[i]).ln();
            let log_co = (closes[i] / opens[i]).ln();
            let term = 0.5 * log_hl * log_hl - (2.0 * 2.0f64.ln() - 1.0) * log_co * log_co;
            sum += term;
        }

        let vol = (sum / n as f64).max(0.0).sqrt() * self.annualization_factor.sqrt();
        Some(vol)
    }
}
