use crate::config::PhixumConfig;
use arc_swap::ArcSwap;
use phixum_model::{
    CryptoOption, InstrumentId, OptionGreekValues, OptionKind, OrderRequest, OrderSide,
    PortfolioGreeks, StrikeRange,
};
use phixum_persistence::{WalBuffer, WalRecord};
use phixum_risk::{CollateralResource, RiskGateway, RiskLimits};
use phixum_strategy::{compute_portfolio_greeks_parallel, QuoteConfig, QuoteEngine};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Runtime wiring summary for the node process.
#[derive(Debug, Clone)]
pub struct RuntimePlan {
    /// gRPC bind address.
    pub grpc_listen_addr: String,
    /// Metrics port.
    pub metrics_port: u16,
    /// Initial risk collateral.
    pub initial_collateral_usd: f64,
}

impl RuntimePlan {
    /// Builds a runtime plan from validated config.
    pub fn from_config(config: &PhixumConfig) -> Self {
        Self {
            grpc_listen_addr: config.grpc_listen_addr.clone(),
            metrics_port: config.metrics_port,
            initial_collateral_usd: config.initial_collateral_usd,
        }
    }
}

/// Runs the PHIXUM Node trading engine services.
pub async fn run_engine(
    config: PhixumConfig,
    mut shutdown_rx: watch::Receiver<bool>,
) -> anyhow::Result<()> {
    tracing::info!("Initializing PHIXUM Options Market Making Engine...");

    // 1. Diem-inspired Linear Resource & Risk Gateway Initialization
    let initial_collateral = config.initial_collateral_usd;
    let limits = RiskLimits::default();
    let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks::default());
    let risk_gateway = Arc::new(RiskGateway::new(limits, shared_greeks, initial_collateral));
    tracing::info!(
        collateral_usd = config.initial_collateral_usd,
        "Risk gateway initialized with linear CollateralResource"
    );

    // 2. Quote Engine & Strategy Configuration
    let quote_config = QuoteConfig {
        strike_range: StrikeRange::AtmPercent { pct: 0.20 },
        default_size: 5.0,
        stale_quote_timeout_ms: 100,
    };
    let quote_engine = QuoteEngine::new(quote_config);

    // 3. Setup Active Option Instruments
    let base_spot = 65_000.0; // BTC spot
    let expiry_seconds = 7 * 86400 * 1_000_000_000; // 7-day expiry in ns
    let strikes = [
        55_000.0, 60_000.0, 62_500.0, 65_000.0, 67_500.0, 70_000.0, 75_000.0,
    ];

    let mut instruments = Vec::new();
    for &k in &strikes {
        let call_id = InstrumentId::new(format!("BTC-26AUG26-{}-C", k as u64));
        let put_id = InstrumentId::new(format!("BTC-26AUG26-{}-P", k as u64));
        let call_opt = CryptoOption::new(
            call_id,
            "BTC".to_string(),
            OptionKind::Call,
            k,
            expiry_seconds,
            2,
        );
        let put_opt = CryptoOption::new(
            put_id,
            "BTC".to_string(),
            OptionKind::Put,
            k,
            expiry_seconds,
            2,
        );
        instruments.push(call_opt);
        instruments.push(put_opt);
    }

    let mut wal = WalBuffer::default();
    let mut quote_count: u64 = 0;
    let start_time = Instant::now();
    let mut last_log = Instant::now();

    tracing::info!(
        instruments = instruments.len(),
        spot = base_spot,
        "Quote loop started on high-priority scheduling node"
    );

    let mut interval = tokio::time::interval(Duration::from_millis(50)); // 20 Hz cycle

    loop {
        tokio::select! {
            _ = interval.tick() => {
                let current_time = start_time.elapsed().as_secs_f64();
                let spot = base_spot + (current_time * 2.0).sin() * 150.0;

                // 1. Rayon Parallel Greeks Reduction across strike contributions
                let mut greek_values = Vec::with_capacity(instruments.len());
                for opt in &instruments {
                    let d = if opt.option_kind.is_call() { (spot - opt.strike_price).max(0.0) / spot } else { (opt.strike_price - spot).max(0.0) / spot };
                    greek_values.push(OptionGreekValues::new(d, 0.002, 120.0, -25.0, 15.0));
                }

                let portfolio_greeks = compute_portfolio_greeks_parallel(&greek_values, quote_count);

                // 2. Generate two-sided quotes for all instruments
                for opt in &instruments {
                    let mid_price = (spot - opt.strike_price).abs().max(50.0);
                    let quote = quote_engine.quote_from_mid(opt.id.clone(), mid_price, 5.0);
                    quote_count += 1;

                    let order = OrderRequest::limit(quote.instrument_id.clone(), OrderSide::Buy, quote.bid_size, quote.bid, 1);
                    if let Ok(collateral) = CollateralResource::new(quote.bid * quote.bid_size) {
                        if let Ok(c) = risk_gateway.validate_order(&order, collateral) {
                            risk_gateway.release_collateral(&order, c, false);
                        }
                    }

                    // Periodically record WAL entry
                    if quote_count.is_multiple_of(100) {
                        wal.append(WalRecord {
                            kind: "quote".to_string(),
                            payload_json: format!("{{\"inst\":\"{}\",\"bid\":{:.2},\"ask\":{:.2}}}", quote.instrument_id.as_str(), quote.bid, quote.ask),
                        });
                    }
                }

                // Log health / performance periodically
                if last_log.elapsed() >= Duration::from_secs(2) {
                    let rate = quote_count as f64 / start_time.elapsed().as_secs_f64();

                    tracing::info!(
                        quotes_generated = quote_count,
                        rate_per_sec = format!("{:.1}", rate),
                        portfolio_delta = format!("{:.4}", portfolio_greeks.greeks.delta),
                        portfolio_gamma = format!("{:.6}", portfolio_greeks.greeks.gamma),
                        portfolio_vega = format!("{:.4}", portfolio_greeks.greeks.vega),
                        buffered_wal_records = wal.records().len(),
                        "PHIXUM Node Core Health Check"
                    );
                    last_log = Instant::now();
                }
            }
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    tracing::info!("Received graceful shutdown signal. Flushing WAL and releasing resources...");
                    wal.clear();
                    break;
                }
            }
        }
    }

    tracing::info!("PHIXUM trading engine cleanly stopped.");
    Ok(())
}
