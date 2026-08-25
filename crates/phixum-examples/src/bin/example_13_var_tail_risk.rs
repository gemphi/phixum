//! Example 13: Value-at-Risk & Tail Risk Analytics (Inspired by Nautilus Trader risk examples).

use phixum_analysis::{
    calculate_max_drawdown, expected_shortfall, sharpe_ratio, sortino_ratio, value_at_risk,
};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 13: PORTFOLIO TAIL-RISK & VaR/CVaR (NAUTILUS TRADER)");
    println!("===========================================================================");

    let returns = vec![
        0.012, 0.008, -0.015, 0.022, 0.005, -0.035, 0.018, 0.009, -0.004, 0.014, -0.048, 0.025,
        0.011, -0.008, 0.019,
    ];

    let sharpe = sharpe_ratio(&returns, 0.0, 365.25).unwrap_or(0.0);
    let sortino = sortino_ratio(&returns, 0.0, 365.25).unwrap_or(0.0);
    let var_95 = value_at_risk(&returns, 0.95).unwrap_or(0.0);
    let cvar_95 = expected_shortfall(&returns, 0.95).unwrap_or(0.0);

    let equity = vec![
        100_000.0, 101_200.0, 102_000.0, 100_470.0, 102_680.0, 99_086.0, 100_869.0,
    ];
    let mdd = calculate_max_drawdown(&equity)
        .map(|r| r.max_drawdown_pct)
        .unwrap_or(0.0);

    println!("\n[+] Sample Return Periods : {}", returns.len());
    println!("[+] Annualized Sharpe     : {:.2}", sharpe);
    println!("[+] Annualized Sortino    : {:.2}", sortino);
    println!("[+] Max Drawdown          : {:.2}%", mdd * 100.0);
    println!("[+] 95% Historical VaR    : {:.2}%", var_95 * 100.0);
    println!("[+] 95% Expected Shortfall: {:.2}%", cvar_95 * 100.0);

    println!("\n[OK] Tail-risk analytics evaluated cleanly.");
}
