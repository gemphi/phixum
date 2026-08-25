use std::collections::VecDeque;

/// Average True Range (ATR) indicator.
#[derive(Debug, Clone)]
pub struct AverageTrueRange {
    period: usize,
    prev_close: Option<f64>,
    trs: VecDeque<f64>,
    current_atr: Option<f64>,
}

impl AverageTrueRange {
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "Period must be > 0");
        Self {
            period,
            prev_close: None,
            trs: VecDeque::with_capacity(period),
            current_atr: None,
        }
    }

    pub fn update(&mut self, high: f64, low: f64, close: f64) -> Option<f64> {
        let tr = match self.prev_close {
            Some(pc) => {
                let hl = high - low;
                let hpc = (high - pc).abs();
                let lpc = (low - pc).abs();
                hl.max(hpc).max(lpc)
            }
            None => high - low,
        };

        self.prev_close = Some(close);

        if self.current_atr.is_none() {
            self.trs.push_back(tr);
            if self.trs.len() == self.period {
                let initial = self.trs.iter().sum::<f64>() / self.period as f64;
                self.current_atr = Some(initial);
                return Some(initial);
            }
            None
        } else {
            let next =
                (self.current_atr.unwrap() * (self.period as f64 - 1.0) + tr) / self.period as f64;
            self.current_atr = Some(next);
            Some(next)
        }
    }
}
