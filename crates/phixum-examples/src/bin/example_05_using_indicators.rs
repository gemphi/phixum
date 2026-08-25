//! Example 05: Technical & Volatility Indicators (Inspired by Nautilus Trader Example 07).

use phixum_indicators::{BollingerBands, ExponentialMovingAverage, RelativeStrengthIndex};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 05: STREAMING QUANTITATIVE INDICATORS (NAUTILUS TRADER)");
    println!("===========================================================================");

    let mut ema = ExponentialMovingAverage::new(10);
    let mut bb = BollingerBands::new(10, 2.0);
    let mut rsi = RelativeStrengthIndex::new(14);

    let price_series = [
        65000.0, 65050.0, 65100.0, 65080.0, 65120.0, 65200.0, 65180.0, 65250.0, 65300.0, 65350.0,
        65400.0, 65380.0, 65450.0, 65500.0, 65550.0,
    ];

    println!(
        "\n{:<6} | {:<9} | {:<9} | {:<9} | {:<9} | {:<6}",
        "Step", "Price", "EMA(10)", "BB Upper", "BB Lower", "RSI(14)"
    );
    println!("---------------------------------------------------------------------------");

    for (idx, &p) in price_series.iter().enumerate() {
        let ema_val = ema.update(p);
        let bb_val = bb.update(p);
        let rsi_val = rsi.update(p);

        let bb_upper = bb_val
            .map(|b| format!("${:.1}", b.upper))
            .unwrap_or_else(|| "-".to_string());
        let bb_lower = bb_val
            .map(|b| format!("${:.1}", b.lower))
            .unwrap_or_else(|| "-".to_string());
        let rsi_str = rsi_val
            .map(|r| format!("{:.1}", r))
            .unwrap_or_else(|| "-".to_string());

        println!(
            "{:<6} | ${:<8.1} | ${:<8.1} | {:<9} | {:<9} | {:<6}",
            idx + 1,
            p,
            ema_val,
            bb_upper,
            bb_lower,
            rsi_str
        );
    }
    println!("---------------------------------------------------------------------------");
    println!("[OK] Indicators calculated in zero-allocation constant time.");
}
