//! Example 06: Cascaded Indicators Pipeline (Inspired by Nautilus Trader Example 08).

use phixum_indicators::{ExponentialMovingAverage, SimpleMovingAverage};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 06: CASCADED INDICATORS PIPELINE (NAUTILUS TRADER)");
    println!("===========================================================================");

    // Cascade 1: EMA of Price
    let mut price_ema = ExponentialMovingAverage::new(5);
    // Cascade 2: SMA of the EMA (Smoothed signal line)
    let mut signal_sma = SimpleMovingAverage::new(3);

    let raw_prices = [
        100.0, 102.0, 101.0, 105.0, 107.0, 110.0, 108.0, 112.0, 115.0,
    ];

    println!(
        "\n{:<6} | {:<10} | {:<12} | {:<15}",
        "Step", "Raw Price", "Stage 1 (EMA)", "Stage 2 (Signal SMA)"
    );
    println!("---------------------------------------------------------------------------");

    for (i, &p) in raw_prices.iter().enumerate() {
        let ema_out = price_ema.update(p);
        let sma_out = signal_sma.update(ema_out);

        let sma_str = sma_out
            .map(|s| format!("{:.2}", s))
            .unwrap_or_else(|| "-".to_string());
        println!(
            "{:<6} | {:<10.2} | {:<12.2} | {:<15}",
            i + 1,
            p,
            ema_out,
            sma_str
        );
    }
    println!("---------------------------------------------------------------------------");
    println!("[OK] Cascaded indicator pipeline evaluated cleanly.");
}
