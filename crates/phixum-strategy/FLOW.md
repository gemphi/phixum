# Quoting Strategy Flow (`FLOW.md`)

This document maps the flow of market updates, calculations, and quoting decisions across strategy components.

---

## 1. Options Market Making Flow Shape

The strategy layer integrates quantitative math, real-time risk controls, and ML optimizations into a single loop:

```
                          [Real-Time Spot Tick]
                                    │
                                    ▼
                        [OptionChainManager Node]
                                    │
                 ┌──────────────────┴──────────────────┐
                 ▼ (Parallel Math Task)                ▼ (ML Inference)
         [BlockStmGreeks] (Rayon Pool)         [SpreadOptimiser] (ML)
                 │                                     │
                 ▼ (Delta/Vega Greeks)                 ▼ (Optimal Spreads)
         [QuoteEngine (Thread Core 1)] <═══════════════┘
                 │
                 ▼ (Submit Quote Level)
         [RiskGateway Gatekeeper]
                 │
                 ▼ (Linear Collateral Move)
         [OrderManager Executor]
```

---

## 2. In-Depth Component Interactions

* **Lock-Free Reads**: The `QuoteEngine` loads state snapshots using `ArcSwap::load()`. This avoids any lock acquisition overhead on the quoting hot path, keeping execution latencies below 10 microseconds.
* **Parallel Reductions**: Math-heavy portfolio risk aggregates are offloaded to a dedicated Rayon pool. This keeps the core thread unblocked to handle high-frequency market updates.
