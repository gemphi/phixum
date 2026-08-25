//! Example 04: Portfolio Ledger & Position Accounting (Inspired by Nautilus Trader Example 05).

use phixum_core::Currency;
use phixum_model::InstrumentId;
use phixum_portfolio::{Account, MarginCalculator, Position};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 04: PORTFOLIO & POSITION BOOKKEEPING (NAUTILUS TRADER)");
    println!("===========================================================================");

    let mut account = Account::new("master-trading-account");
    account.deposit(Currency::usd(), 100_000.0);

    let instrument = InstrumentId::new("BTCUSDT".to_string());
    let mut position = Position::new(instrument.clone());

    println!(
        "\n[+] Initial Cash Balance: ${:.2}",
        account.get_balance(&Currency::usd())
    );

    // 1. Buy 2.0 BTC @ $65,000
    position.apply_fill(2.0, 65000.0);
    println!(
        "  Trade 1: Buy 2.0 BTC @ $65,000 -> Position: {:.2} BTC, AvgEntry: ${:.2}",
        position.quantity, position.avg_entry_price
    );

    // 2. Sell 1.0 BTC @ $66,000 (Partial close)
    let pnl_before = position.realized_pnl;
    position.apply_fill(-1.0, 66000.0);
    let pnl_trade2 = position.realized_pnl - pnl_before;
    println!(
        "  Trade 2: Sell 1.0 BTC @ $66,000 -> Realized PnL: +${:.2}, Position: {:.2} BTC",
        pnl_trade2, position.quantity
    );

    // 3. Side Flip: Sell 2.0 BTC @ $67,000 (Flips long to short)
    let pnl_before_flip = position.realized_pnl;
    position.apply_fill(-2.0, 67000.0);
    let pnl_trade3 = position.realized_pnl - pnl_before_flip;
    println!("  Trade 3: Sell 2.0 BTC @ $67,000 (Flip) -> Realized PnL: +${:.2}, Position: {:.2} BTC, AvgEntry: ${:.2}", 
        pnl_trade3, position.quantity, position.avg_entry_price
    );

    // Compute Margin Requirement
    let margin_calc = MarginCalculator::new(0.10, 0.05); // 10% IM, 5% MM
    let req = margin_calc.calculate_for_position(&position, 67000.0);

    println!(
        "\n[+] Initial Margin Required     : ${:.2}",
        req.initial_margin
    );
    println!(
        "[+] Maintenance Margin Required : ${:.2}",
        req.maintenance_margin
    );
    println!("\n[OK] Portfolio and position bookkeeping executed cleanly.");
}
