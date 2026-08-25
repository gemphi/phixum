//! Example 08: Crypto EMA Cross Historical Backtest (Inspired by Nautilus Trader crypto_ema_cross_ethusdt_trade_ticks.py).

use phixum_backtest::{BacktestEngine, HistoricalTick};
use phixum_indicators::ExponentialMovingAverage;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 08: CRYPTO EMA CROSS TICK BACKTEST (NAUTILUS TRADER)");
    println!("===========================================================================");

    let mut engine = BacktestEngine::new(100_000.0);
    let instrument = InstrumentId::new("BTCUSDT".to_string());

    let mut fast_ema = ExponentialMovingAverage::new(10);
    let mut slow_ema = ExponentialMovingAverage::new(25);

    // Replay 100 price steps
    let mut price = 65000.0;
    let mut ticks = Vec::new();

    for i in 0..100 {
        let trend = if i < 50 { 15.0 } else { -10.0 };
        price += trend;
        let ts = (i as u64) * 60_000_000_000;
        let tick = HistoricalTick {
            instrument_id: instrument.clone(),
            bid: price - 0.5,
            ask: price + 0.5,
            timestamp_ns: ts,
        };

        let f = fast_ema.update(price);
        let s = slow_ema.update(price);

        if f > s && i == 20 {
            engine.submit_order(OrderRequest::limit(
                instrument.clone(),
                OrderSide::Buy,
                1.0,
                price + 1.0,
                1,
            ));
        } else if f < s && i == 70 {
            engine.submit_order(OrderRequest::limit(
                instrument.clone(),
                OrderSide::Sell,
                1.0,
                price - 1.0,
                1,
            ));
        }

        ticks.push(tick);
    }

    let summary = engine.run(ticks);
    println!("\n[+] Initial Capital : ${:.2}", summary.initial_cash);
    println!("[+] Final Equity    : ${:.2}", summary.final_equity);
    println!("[+] Net PnL         : ${:+.2}", summary.total_pnl);
    println!("[+] Total Fills     : {}", summary.fills_count);

    println!("\n[OK] Historical tick backtest completed successfully.");
}
