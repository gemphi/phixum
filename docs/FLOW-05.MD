# FLOW-05 · Pricing → Strategy Quote Surface

**Value Pair**: `phixum-pricing` ↔ `phixum-strategy`
**Adapter Code**: `FLOW-05`
**Intent**: Deliver continuously refreshed volatility surfaces and greeks into the quoting loop with lock-free semantics.

## Overview
`phixum-pricing` produces `VolSurfaceSnapshot` and `PortfolioGreeks`. `phixum-strategy` consumes them through `ArcSwap` snapshots inside the `QuoteEngine` to adjust spreads and size dynamically.

## Communication Diagram
```
[phixum-pricing::SurfacePublisher]
             │  (ArcSwap<VolSurfaceSnapshot>)
             ▼
[Adapter::pricing::StrategySurface]
             │  (Rayon reduce → Thread local copy)
             ▼
[phixum-strategy::QuoteEngine]
```

## Adapter & Configuration Map
- Adapter: `pricing::strategy::surface_link`
- Configuration Keys:
  - `surface_tier`: front, mid, far expiration buckets
  - `refresh_budget_ms`: TTL for accepting cached surface
- Data Contract: `VolSurfaceSnapshot`, `PortfolioGreeks`, `Quote`

## KLogic Pattern
Lives on `LBRAN-01` as the high-speed artery carrying analytic values into tactical decisions. KLogic tags: `pricing.surface`, `strategy.loop`, `snapshots.arc_swap`.

## DevOps & Observability
- Prometheus histogram `surface_publish_latency_ms`
- Alert when `refresh_budget_ms` breached for two cycles
- Grafana heatmap “Surface Drift per Tenor” fed by this flow
