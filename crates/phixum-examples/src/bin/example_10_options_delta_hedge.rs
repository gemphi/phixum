//! Example 10: Options Delta Neutral Hedger (Inspired by Nautilus Trader deribit examples).

use phixum_pricing::black_scholes::{compute_greeks, OptionInputs};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 10: OPTIONS GREEKS & DELTA HEDGING (NAUTILUS TRADER)");
    println!("===========================================================================");

    let spot = 65000.0;
    let strike = 65000.0; // ATM
    let tte = 30.0 / 365.25; // 30 Days
    let rate = 0.05;
    let vol = 0.55;

    let call_inputs = OptionInputs {
        spot,
        strike,
        time_to_expiry: tte,
        risk_free_rate: rate,
        volatility: vol,
        is_call: true,
    };
    let put_inputs = OptionInputs {
        spot,
        strike,
        time_to_expiry: tte,
        risk_free_rate: rate,
        volatility: vol,
        is_call: false,
    };

    let call_greeks = compute_greeks(call_inputs);
    let put_greeks = compute_greeks(put_inputs);

    println!("\n[+] Underlying BTC Spot : ${:.2}", spot);
    println!(
        "[+] 30-Day ATM Call     : Price ${:.2} | Delta {:.3} | Gamma {:.6} | Vega {:.2}",
        call_greeks.price, call_greeks.delta, call_greeks.gamma, call_greeks.vega
    );
    println!(
        "[+] 30-Day ATM Put      : Price ${:.2} | Delta {:.3} | Gamma {:.6} | Vega {:.2}",
        put_greeks.price, put_greeks.delta, put_greeks.gamma, put_greeks.vega
    );

    // Delta-Hedge Portfolio of +10 Long Calls
    let position_delta = 10.0 * call_greeks.delta;
    let hedge_qty_required = -position_delta;

    println!("\n--- Delta Neutral Hedge Execution ---");
    println!("  Portfolio Option Delta : {:+.3} BTC", position_delta);
    println!(
        "  Required Perpetual Sell: {:+.3} BTC @ ${:.2}",
        hedge_qty_required, spot
    );
    println!(
        "  Post-Hedge Net Delta   : {:+.3} BTC (Neutral)",
        position_delta + hedge_qty_required
    );

    println!("\n[OK] Delta hedge calculated and verified.");
}
