use async_trait::async_trait;
use phixum_model::InstrumentId;
use serde::{Deserialize, Serialize};

/// Trading signal action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Signal {
    Buy,
    Sell,
    Hold,
    Close,
}

/// Strategy signal event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrategySignal {
    pub instrument_id: InstrumentId,
    pub signal: Signal,
    pub strength: f64,
    pub timestamp_ns: u64,
}

/// Strategy execution context.
#[derive(Debug, Clone)]
pub struct StrategyContext {
    pub strategy_name: String,
    pub is_live: bool,
}

/// Base trait for trading strategies.
#[async_trait]
pub trait Strategy: Send + Sync {
    fn name(&self) -> &str;
    async fn on_tick(&mut self, price: f64, timestamp_ns: u64) -> Option<StrategySignal>;
    async fn on_bar(
        &mut self,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
        volume: f64,
    ) -> Option<StrategySignal>;
}
