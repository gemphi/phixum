/// Exponential Moving Average (EMA).
#[derive(Debug, Clone)]
pub struct ExponentialMovingAverage {
    period: usize,
    alpha: f64,
    current: Option<f64>,
}

impl ExponentialMovingAverage {
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "Period must be > 0");
        let alpha = 2.0 / (period as f64 + 1.0);
        Self {
            period,
            alpha,
            current: None,
        }
    }

    pub fn update(&mut self, value: f64) -> f64 {
        match self.current {
            Some(prev) => {
                let next = self.alpha * value + (1.0 - self.alpha) * prev;
                self.current = Some(next);
                next
            }
            None => {
                self.current = Some(value);
                value
            }
        }
    }

    pub fn value(&self) -> Option<f64> {
        self.current
    }

    pub fn period(&self) -> usize {
        self.period
    }
}
