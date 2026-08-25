//! Example 07: L2 OrderBook Imbalance (Inspired by Nautilus Trader crypto_orderbook_imbalance.py).

use phixum_data::OrderBookL2;
use phixum_model::InstrumentId;

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 07: L2 ORDER BOOK IMBALANCE & MICRO-PRICE (NAUTILUS TRADER)");
    println!("===========================================================================");

    let instrument = InstrumentId::new("BTCUSDT".to_string());
    let mut book = OrderBookL2::new(instrument.clone());

    // Populate Bids
    book.update_bid(65000.0, 5.0);
    book.update_bid(64995.0, 10.0);
    book.update_bid(64990.0, 20.0);

    // Populate Asks
    book.update_ask(65001.0, 1.5);
    book.update_ask(65005.0, 8.0);
    book.update_ask(65010.0, 15.0);

    let bbo = book.best_bid_ask().unwrap();
    let mid = bbo.mid_price();

    let obi = (bbo.best_bid_size - bbo.best_ask_size) / (bbo.best_bid_size + bbo.best_ask_size);
    let micro_price = (bbo.best_bid_size * bbo.best_ask + bbo.best_ask_size * bbo.best_bid)
        / (bbo.best_bid_size + bbo.best_ask_size);

    println!("\n[+] Instrument       : {}", instrument);
    println!(
        "[+] Best Bid         : ${:.1} (Size: {:.2} BTC)",
        bbo.best_bid, bbo.best_bid_size
    );
    println!(
        "[+] Best Ask         : ${:.1} (Size: {:.2} BTC)",
        bbo.best_ask, bbo.best_ask_size
    );
    println!("[+] Mid-Price        : ${:.2}", mid);
    println!(
        "[+] Book Imbalance   : {:+.4} (Strong Buying Pressure)",
        obi
    );
    println!(
        "[+] Micro-Price      : ${:.2} (Shift: {:+.2} USD)",
        micro_price,
        micro_price - mid
    );

    println!("\n[OK] Order book imbalance and micro-price calculated cleanly.");
}
