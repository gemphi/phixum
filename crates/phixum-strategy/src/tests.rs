use super::*;
use phixum_model::{InstrumentId, OptionGreekValues, StrikeRange};

#[test]
fn quote_engine_generates_two_sided_quote() {
    let engine = QuoteEngine::new(QuoteConfig {
        strike_range: StrikeRange::Fixed(vec![100.0]),
        default_size: 1.0,
        stale_quote_timeout_ms: 1_000,
    });
    let quote = engine.quote_from_mid(InstrumentId::from("BTC-TEST"), 10.0, 1.0);
    assert_eq!(quote.bid, 9.0);
    assert_eq!(quote.ask, 11.0);
}

#[test]
fn parallel_greeks_reduce_values() {
    let greeks = OptionGreekValues::new(1.0, 2.0, 3.0, 4.0, 5.0);
    let portfolio = compute_portfolio_greeks_parallel(&[greeks, greeks], 7);
    assert_eq!(portfolio.greeks.delta, 2.0);
    assert_eq!(portfolio.ts_event, 7);
}

#[test]
fn delta_hedger_decides_when_outside_band() {
    let hedger = DeltaHedger::new(0.5);
    assert_eq!(hedger.decide(0.75), HedgeDecision::Sell { quantity: 0.25 });
}
