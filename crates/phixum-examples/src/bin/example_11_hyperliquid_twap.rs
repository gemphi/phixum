//! Example 11: Hyperliquid TWAP Order Execution (Inspired by Nautilus Trader hyperliquid live examples).

use phixum_model::{InstrumentId, OrderSide};
use phixum_trading::TwapExecutor;

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 11: HYPERLIQUID TWAP ORDER EXECUTION (NAUTILUS TRADER)");
    println!("===========================================================================");

    let instrument = InstrumentId::new("BTC-PERP".to_string());
    let mut twap = TwapExecutor::new(instrument, OrderSide::Buy, 10.0, 5); // 10 BTC across 5 slices
    let mut child_slices = Vec::new();

    while let Some(slice) = twap.next_slice(64950.0) {
        child_slices.push(slice);
    }

    println!("\n[+] Parent Order : BUY 10.0 BTC-PERP @ $64,950.00");
    println!("[+] Total Slices : {}\n", child_slices.len());

    for (i, s) in child_slices.iter().enumerate() {
        println!(
            "  Slice #{}: Route {:?} {:.2} BTC @ ${:.2} to Hyperliquid DEX",
            i + 1,
            s.side,
            s.quantity,
            s.price
        );
    }

    println!("\n[OK] TWAP order sliced and routed successfully.");
}
