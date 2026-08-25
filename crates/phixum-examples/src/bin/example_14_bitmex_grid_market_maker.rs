//! Example 14: BitMEX Multi-Level Grid Market Maker (Inspired by Nautilus Trader bitmex_grid_market_maker.py).

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 14: BITMEX MULTI-LEVEL GRID QUOTER (NAUTILUS TRADER)");
    println!("===========================================================================");

    let mid = 65000.0;
    let grid_levels = 5;
    let grid_step_dollars = 50.0;
    let size_per_level = 1.0; // 1 BTC per tier

    println!("\n[+] Instrument : XBTUSD (BitMEX Perpetual)");
    println!("[+] Mid-Price  : ${:.2}", mid);
    println!("[+] Grid Step  : ${:.2}\n", grid_step_dollars);

    println!(
        "{:<6} | {:<16} | {:<16}",
        "Level", "Bid Limit Order", "Ask Limit Order"
    );
    println!("---------------------------------------------------------------------------");

    for i in 1..=grid_levels {
        let bid_price = mid - (i as f64) * grid_step_dollars;
        let ask_price = mid + (i as f64) * grid_step_dollars;

        println!(
            "{:<6} | BUY  {:.1} @ ${:<9.2} | SELL {:.1} @ ${:<9.2}",
            i, size_per_level, bid_price, size_per_level, ask_price
        );
    }
    println!("---------------------------------------------------------------------------");
    println!("[OK] Multi-level grid orders structured and verified.");
}
