//! phixum-backtest — Historical event simulation, replay clocks, and realistic order matching simulation with latency and slippage models.

pub mod engine;
pub mod matching_sim;

pub use engine::{BacktestEngine, BacktestResult, HistoricalTick};
pub use matching_sim::{LatencyModel, SimulatedMatch, SlippageModel};

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::{InstrumentId, OrderRequest, OrderSide};

    #[test]
    fn test_backtest_tick_simulation() {
        let inst = InstrumentId::new("BTC-PERP".to_string());
        let mut engine = BacktestEngine::new(100_000.0);

        let ticks = vec![
            HistoricalTick {
                instrument_id: inst.clone(),
                bid: 65000.0,
                ask: 65005.0,
                timestamp_ns: 1000,
            },
            HistoricalTick {
                instrument_id: inst.clone(),
                bid: 65010.0,
                ask: 65015.0,
                timestamp_ns: 2000,
            },
            HistoricalTick {
                instrument_id: inst.clone(),
                bid: 65050.0,
                ask: 65055.0,
                timestamp_ns: 3000,
            },
        ];

        let order = OrderRequest::limit(inst.clone(), OrderSide::Buy, 1.0, 65005.0, 1);
        engine.submit_order(order);

        let res = engine.run(ticks);
        assert_eq!(res.fills_count, 1);
        assert!(res.final_equity >= 100_000.0);
    }
}
