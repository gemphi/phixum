# Writing Strategies & Signal Engines

All PHIXUM trading strategies implement the asynchronous `Strategy` trait from `phixum-trading`.

---

## 1. Strategy Trait Interface

```rust
use async_trait::async_trait;
use phixum_data::Bar;
use phixum_model::{MarketDataTick, OrderRequest};

#[async_trait]
pub trait Strategy: Send + Sync {
    async fn on_tick(&mut self, tick: &MarketDataTick) -> Option<OrderRequest>;
    async fn on_bar(&mut self, bar: &Bar) -> Option<OrderRequest>;
}
```

---

## 2. Example: EMA Trend Follower

```rust
use async_trait::async_trait;
use phixum_indicators::ExponentialMovingAverage;
use phixum_model::{InstrumentId, MarketDataTick, OrderRequest, OrderSide};
use phixum_trading::Strategy;

pub struct EmaCrossStrategy {
    instrument_id: InstrumentId,
    fast_ema: ExponentialMovingAverage,
    slow_ema: ExponentialMovingAverage,
    position: f64,
}

impl EmaCrossStrategy {
    pub fn new(instrument_id: InstrumentId, fast: usize, slow: usize) -> Self {
        Self {
            instrument_id,
            fast_ema: ExponentialMovingAverage::new(fast),
            slow_ema: ExponentialMovingAverage::new(slow),
            position: 0.0,
        }
    }
}

#[async_trait]
impl Strategy for EmaCrossStrategy {
    async fn on_tick(&mut self, tick: &MarketDataTick) -> Option<OrderRequest> {
        let f = self.fast_ema.update(tick.price);
        let s = self.slow_ema.update(tick.price);

        if f > s && self.position <= 0.0 {
            self.position = 1.0;
            Some(OrderRequest::limit(self.instrument_id.clone(), OrderSide::Buy, 1.0, tick.ask_price, 1))
        } else if f < s && self.position >= 0.0 {
            self.position = -1.0;
            Some(OrderRequest::limit(self.instrument_id.clone(), OrderSide::Sell, 1.0, tick.bid_price, 1))
        } else {
            None
        }
    }

    async fn on_bar(&mut self, _bar: &phixum_data::Bar) -> Option<OrderRequest> {
        None
    }
}
```
