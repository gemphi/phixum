//! phixum-research - Quantitative performance benchmarks, model training, and latency analysis.

use arc_swap::ArcSwap;
use phixum_model::{
    InstrumentId, OptionGreekValues, OrderRequest, OrderSide, PortfolioGreeks, StrikeRange,
};
use phixum_pricing::{
    black_scholes::{compute_greeks, OptionInputs},
    black_scholes_greeks, black_scholes_greeks_exact, imply_vol,
};
use phixum_risk::{CollateralResource, RiskGateway, RiskLimits};
use phixum_strategy::{compute_portfolio_greeks_parallel, QuoteConfig, QuoteEngine};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║       PHIXUM OPTIONS TRADING ENGINE: QUANTITATIVE BENCHMARKS     ║");
    println!("║       Evaluating Latency, Throughput & Rayon Multi-Core Limits   ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    benchmark_black_scholes_f32_hot_path();
    benchmark_black_scholes_f64_exact();
    benchmark_halley_implied_volatility();
    benchmark_rayon_portfolio_greeks_reduction();
    benchmark_quote_pipeline_throughput();
}

fn benchmark_black_scholes_f32_hot_path() {
    const ITERS: usize = 1_000_000;
    let inputs = OptionInputs {
        spot: 65_000.0,
        strike: 65_000.0,
        time_to_expiry: 30.0 / 365.25,
        risk_free_rate: 0.05,
        volatility: 0.55,
        is_call: true,
    };

    // Warm-up
    for _ in 0..10_000 {
        black_box(compute_greeks(inputs));
    }

    let start = Instant::now();
    for _ in 0..ITERS {
        black_box(compute_greeks(inputs));
    }
    let elapsed = start.elapsed();
    let ns_per_step = elapsed.as_nanos() as f64 / ITERS as f64;
    let evals_per_sec = (ITERS as f64 / elapsed.as_secs_f64()) / 1_000_000.0;

    println!("─── 1. Black-Scholes Hot Path (f32/f64 Fast Path) ───");
    println!("  Iterations       : {:>12}", ITERS);
    println!(
        "  Total Elapsed    : {:>12.3} ms",
        elapsed.as_secs_f64() * 1000.0
    );
    println!(
        "  Latency per Step : {:>12.2} ns  (Hard Target: < 100.0 ns)",
        ns_per_step
    );
    println!(
        "  Throughput       : {:>12.2} Million evals/sec",
        evals_per_sec
    );
    println!(
        "  Target Status    : {}\n",
        if ns_per_step < 100.0 {
            "✅ PASSED (Within Spec)"
        } else {
            "⚠️ EXCEEDS"
        }
    );
}

fn benchmark_black_scholes_f64_exact() {
    const ITERS: usize = 500_000;
    let spot = 65_000.0;
    let strike = 65_000.0;
    let vol = 0.55;
    let rate = 0.05;
    let tte = 30.0 / 365.25;

    let start = Instant::now();
    for _ in 0..ITERS {
        black_box(black_scholes_greeks_exact(
            spot, rate, rate, vol, true, strike, tte,
        ));
    }
    let elapsed = start.elapsed();
    let ns_per_step = elapsed.as_nanos() as f64 / ITERS as f64;

    println!("─── 2. Black-Scholes Exact (f64 Full Greek Vectors) ───");
    println!("  Iterations       : {:>12}", ITERS);
    println!("  Latency per Step : {:>12.2} ns", ns_per_step);
    println!(
        "  Throughput       : {:>12.2} Million evals/sec\n",
        (ITERS as f64 / elapsed.as_secs_f64()) / 1_000_000.0
    );
}

fn benchmark_halley_implied_volatility() {
    const ITERS: usize = 100_000;
    let spot = 65_000.0;
    let strike = 65_000.0;
    let market_price = 3_450.0;
    let rate = 0.05;
    let tte = 30.0 / 365.25;

    let start = Instant::now();
    for _ in 0..ITERS {
        black_box(imply_vol(market_price, spot, strike, tte, rate, true));
    }
    let elapsed = start.elapsed();
    let us_per_step = (elapsed.as_nanos() as f64 / ITERS as f64) / 1000.0;

    println!("─── 3. Implied Volatility Solver (Halley 2nd-Order Iteration) ───");
    println!("  Iterations       : {:>12}", ITERS);
    println!("  Latency per Step : {:>12.3} µs", us_per_step);
    println!(
        "  Throughput       : {:>12.2} Inversions/sec\n",
        ITERS as f64 / elapsed.as_secs_f64()
    );
}

fn benchmark_rayon_portfolio_greeks_reduction() {
    const NUM_STRIKES: usize = 10_000;
    const CHAINS: usize = 100;

    let mut greek_values = Vec::with_capacity(NUM_STRIKES);
    for i in 0..NUM_STRIKES {
        let delta = 0.5 + (i as f64 * 0.00001);
        let gamma = 0.002;
        let vega = 120.0;
        let theta = -25.0;
        let rho = 15.0;
        greek_values.push(OptionGreekValues::new(delta, gamma, vega, theta, rho));
    }

    let start = Instant::now();
    for i in 0..CHAINS {
        let greeks = compute_portfolio_greeks_parallel(&greek_values, i as u64);
        black_box(greeks);
    }
    let elapsed = start.elapsed();
    let ms_per_chain = (elapsed.as_secs_f64() * 1000.0) / CHAINS as f64;

    println!("─── 4. Rayon Portfolio Greeks Multi-Core Reduction ───");
    println!("  Strikes per Chain: {:>12}", NUM_STRIKES);
    println!("  Chains Reduced   : {:>12}", CHAINS);
    println!(
        "  Latency / Chain  : {:>12.3} ms  (Hard Target: < 10.0 ms)",
        ms_per_chain
    );
    println!(
        "  Throughput       : {:>12.0} Strikes / Sec",
        (NUM_STRIKES * CHAINS) as f64 / elapsed.as_secs_f64()
    );
    println!(
        "  Target Status    : {}\n",
        if ms_per_chain < 10.0 {
            "✅ PASSED (Within Spec)"
        } else {
            "⚠️ EXCEEDS"
        }
    );
}

fn benchmark_quote_pipeline_throughput() {
    const QUOTES_COUNT: usize = 200_000;
    let quote_config = QuoteConfig {
        strike_range: StrikeRange::AtmPercent { pct: 0.20 },
        default_size: 5.0,
        stale_quote_timeout_ms: 100,
    };
    let engine = QuoteEngine::new(quote_config);

    let initial_collateral = 10_000_000.0;
    let limits = RiskLimits::default();
    let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks::default());
    let risk_gateway = RiskGateway::new(limits, shared_greeks, initial_collateral);

    let id = InstrumentId::new("BTC-26AUG26-65000-C".to_string());

    let start = Instant::now();
    let mut generated = 0;
    for _ in 0..QUOTES_COUNT {
        let quote = engine.quote_from_mid(id.clone(), 2500.0, 10.0);
        let order = OrderRequest::limit(
            quote.instrument_id.clone(),
            OrderSide::Buy,
            quote.bid_size,
            quote.bid,
            1,
        );

        let collateral =
            CollateralResource::new(quote.bid * quote.bid_size).expect("valid collateral");
        if let Ok(c) = risk_gateway.validate_order(&order, collateral) {
            risk_gateway.release_collateral(&order, c, false);
            generated += 1;
        }
    }
    let elapsed = start.elapsed();
    let quotes_per_sec = generated as f64 / elapsed.as_secs_f64();

    println!("─── 5. Full Quoting Engine + Risk Gateway Pipeline ───");
    println!("  Quotes Evaluated : {:>12}", generated);
    println!(
        "  Total Elapsed    : {:>12.3} ms",
        elapsed.as_secs_f64() * 1000.0
    );
    println!(
        "  Throughput Rate  : {:>12.0} Quotes / Sec  (Hard Target: > 10,000)",
        quotes_per_sec
    );
    println!(
        "  Target Status    : {}\n",
        if quotes_per_sec > 10_000.0 {
            "✅ PASSED (Within Spec)"
        } else {
            "⚠️ EXCEEDS"
        }
    );
}
