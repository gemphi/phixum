//! Example 03: Stateful Multi-Resolution Bar Aggregator (Inspired by Nautilus Trader Example 03).

use phixum_data::{BarAggregator, BarType};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 03: BAR AGGREGATION FROM STREAMING TICKS (NAUTILUS TRADER)");
    println!("===========================================================================");

    // Create a 5-tick bar aggregator
    let mut agg = BarAggregator::new(BarType::Tick { count: 5 });
    let mut completed_bars = Vec::new();

    // Stream 12 ticks
    let prices = [
        65000.0, 65020.0, 64990.0, 65010.0, 65050.0, 65060.0, 65040.0, 65080.0, 65070.0, 65100.0,
        65090.0, 65110.0,
    ];
    for (idx, &p) in prices.iter().enumerate() {
        let ts = (idx as u64) * 1_000_000_000;
        if let Some(bar) = agg.add_tick(p, 1.0, ts) {
            completed_bars.push(bar);
        }
    }

    println!("\n[+] Total Ingress Ticks : {}", prices.len());
    println!("[+] Completed Bars      : {}\n", completed_bars.len());

    for (idx, b) in completed_bars.iter().enumerate() {
        println!(
            "  Bar #{}: Open ${:.1} | High ${:.1} | Low ${:.1} | Close ${:.1} | Vol {:.1}",
            idx + 1,
            b.open,
            b.high,
            b.low,
            b.close,
            b.volume
        );
    }
    println!("\n[OK] Bar aggregation executed cleanly.");
}
