# FLOW-23 · Deribit → ML Market Feature Feed

**Value Pair**: `phixum-deribit` ↔ `phixum-ml`
**Adapter Code**: `FLOW-23`
**Intent**: Supply real-time market features directly from the venue adapter into the ML inference layer.

## Overview
`phixum-deribit` publishes best bid/ask, order imbalance, and funding rates. `phixum-ml` enriches these features with historical context to produce signals for the strategy branch.

## Communication Diagram
```
[phixum-deribit::FeaturePublisher]
             │  (tokio::sync::broadcast)
             ▼
[Adapter::deribit::MlFeatureIngress]
             │  (FeatureVector builder)
             ▼
[phixum-ml::OnlineInference]
```

## Adapter & Configuration Map
- Adapter: `deribit::ml::feature_ingress`
- Configuration Keys:
  - `feature_window`: sliding window length (ticks)
  - `normalization`: {zscore, minmax}
- Data Contract: `FeatureVector`, `Timestamp`, `InstrumentId`

## KLogic Pattern
Connects ingress data to analytical feedback instruments. KLogic tags: `deribit.ml`, `feature.online`, `window.sliding`.

## DevOps & Observability
- Prometheus gauge `ml_feature_window_fill`
- Alert when normalization diverges >5σ
- Terraform variable `ml_ingress_replicas`
