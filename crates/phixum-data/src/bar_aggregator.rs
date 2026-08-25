use serde::{Deserialize, Serialize};

/// Type of bar resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BarType {
    Time { duration_ms: u64 },
    Tick { count: usize },
    Volume { threshold: u64 },
}

/// Standard OHLCV Bar structure.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub timestamp_ns: u64,
}

/// Aggregates individual ticks into OHLCV bars.
#[derive(Debug, Clone)]
pub struct BarAggregator {
    bar_type: BarType,
    current_bar: Option<Bar>,
    ticks_in_bar: usize,
    volume_in_bar: f64,
    bar_start_ms: u64,
}

impl BarAggregator {
    pub fn new(bar_type: BarType) -> Self {
        Self {
            bar_type,
            current_bar: None,
            ticks_in_bar: 0,
            volume_in_bar: 0.0,
            bar_start_ms: 0,
        }
    }

    pub fn add_tick(&mut self, price: f64, volume: f64, timestamp_ns: u64) -> Option<Bar> {
        let ts_ms = timestamp_ns / 1_000_000;

        let should_close = match self.bar_type {
            BarType::Time { duration_ms } => {
                if self.bar_start_ms == 0 {
                    self.bar_start_ms = (ts_ms / duration_ms) * duration_ms;
                    false
                } else {
                    ts_ms >= self.bar_start_ms + duration_ms
                }
            }
            BarType::Tick { count } => self.ticks_in_bar + 1 >= count,
            BarType::Volume { threshold } => self.volume_in_bar + volume >= threshold as f64,
        };

        let mut completed_bar = None;

        if should_close && self.current_bar.is_some() {
            // Finalize current bar
            let mut bar = self.current_bar.take().unwrap();
            bar.high = bar.high.max(price);
            bar.low = bar.low.min(price);
            bar.close = price;
            bar.volume += volume;
            completed_bar = Some(bar);

            // Reset state
            self.ticks_in_bar = 0;
            self.volume_in_bar = 0.0;
            if let BarType::Time { duration_ms } = self.bar_type {
                self.bar_start_ms = (ts_ms / duration_ms) * duration_ms;
            }
        }

        if let Some(ref mut bar) = self.current_bar {
            bar.high = bar.high.max(price);
            bar.low = bar.low.min(price);
            bar.close = price;
            bar.volume += volume;
            bar.timestamp_ns = timestamp_ns;
            self.ticks_in_bar += 1;
            self.volume_in_bar += volume;
        } else {
            self.current_bar = Some(Bar {
                open: price,
                high: price,
                low: price,
                close: price,
                volume,
                timestamp_ns,
            });
            self.ticks_in_bar = 1;
            self.volume_in_bar = volume;
        }

        completed_bar
    }
}
