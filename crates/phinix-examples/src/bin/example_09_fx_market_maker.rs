//! Example 09: FX Market Maker (Inspired by Nautilus Trader fx_market_maker_gbpusd_bars.py).

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 09: FX CONTINUOUS MARKET MAKER (NAUTILUS TRADER)");
    println!("===========================================================================");

    let mid_price = 1.2850;
    let target_spread_pips = 1.2;
    let pip_value = 0.0001;

    let half_spread = (target_spread_pips * pip_value) / 2.0;
    let bid = mid_price - half_spread;
    let ask = mid_price + half_spread;

    println!("\n[+] Currency Pair        : GBP/USD");
    println!("[+] Market Mid-Rate      : {:.5}", mid_price);
    println!("[+] Quoted Bid           : {:.5} (Size: 1,000,000)", bid);
    println!("[+] Quoted Ask           : {:.5} (Size: 1,000,000)", ask);
    println!("[+] Target Spread        : {:.1} pips", target_spread_pips);

    println!("\n[OK] Two-sided FX liquidity quotes generated cleanly.");
}
