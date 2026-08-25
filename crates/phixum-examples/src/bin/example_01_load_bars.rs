//! Example 01: Load Historical OHLCV Bars (Inspired by Nautilus Trader Example 01).

use phixum_data::Bar;
use phixum_model::InstrumentId;

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 01: LOAD BARS & TIME-SERIES ITERATION (NAUTILUS TRADER)");
    println!("===========================================================================");

    let instrument = InstrumentId::new("BTCUSDT".to_string());
    let mut bars = Vec::new();

    // Generate synthetic 1-minute OHLCV historical dataset
    let mut price = 65000.0;
    for i in 0..10 {
        let open = price;
        let high = open + 25.0;
        let low = open - 15.0;
        let close = open + 10.0;
        let volume = 15.5 + (i as f64) * 2.0;
        let timestamp_ns = (i as u64) * 60_000_000_000;

        bars.push(Bar {
            open,
            high,
            low,
            close,
            volume,
            timestamp_ns,
        });
        price = close;
    }

    println!(
        "\n[+] Loaded {} historical 1-minute bars for {}\n",
        bars.len(),
        instrument
    );
    println!(
        "{:<6} | {:<9} | {:<9} | {:<9} | {:<9} | {:<8}",
        "Bar #", "Open", "High", "Low", "Close", "Volume"
    );
    println!("---------------------------------------------------------------------------");
    for (idx, b) in bars.iter().enumerate() {
        println!(
            "{:<6} | ${:<8.2} | ${:<8.2} | ${:<8.2} | ${:<8.2} | {:<8.2} BTC",
            idx + 1,
            b.open,
            b.high,
            b.low,
            b.close,
            b.volume
        );
    }
    println!("---------------------------------------------------------------------------");
    println!("[OK] Historical bar catalog loaded successfully.");
}
