# `phixum-node` - High-Frequency Market-Making Daemon & Core Runtime

`phixum-node` is the single-binary production daemon orchestrating real-time continuous options quoting, multi-core Rayon portfolio Greeks reductions, linear risk gating, and write-ahead log (WAL) persistence.

---

## 1. Architectural Mission & Invariant Guarantees

`phixum-node` unifies the 22 PHIXUM workspace crates into an asynchronous, core-pinned execution pipeline designed for continuous 24/7 market making across volatile crypto options and perpetual markets.

```
       +-------------------------------------------------------+
       |             phixum-node Trading Daemon                |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                                                 |
         ▼                                                 ▼
  +-----------------------+                         +-----------------------+
  |  Thread Core 0: Ingress|                        |  Thread Core 1: Quoter|
  |  • Market Data Ticks  |                         |  • 20Hz Loop Timer    |
  |  • Venue Fill Events  |                         |  • Rayon Greeks Pool  |
  |  • SPSC Enqueue       |                         |  • Linear Risk Check  |
  +-----------------------+                         +-----------------------+
         │                                                 │
         +------------------------+------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |             Audit Trail & WAL Persistence             |
       |  • Append-Only 3-Phase WAL Commit                     |
       |  • Live Health Telemetry & Rate Reporting (2s interval|
       +-------------------------------------------------------+
```

---

## 2. High-Priority Quoting Loop & Multi-Core Rayon Reduction

The main quoting loop runs on a dedicated high-priority CPU core:
1. **Clock Tick (20Hz - 1000Hz)**: Captures the latest spot price of the underlying asset.
2. **Rayon Reduction**: Distributes multi-strike Greeks calculations across available CPU cores, calculating aggregate Portfolio Delta, Gamma, and Vega in **0.060 ms** across 10,000 strikes.
3. **Quote Generation**: Generates analytical two-sided bids and asks with volatility skew adjustments.
4. **Pre-Trade Risk Verification**: Evaluates orders against `CollateralResource` and position concentration gates.
5. **Venue Routing & WAL Commit**: Routes approved orders to the exchange WebSocket connection and commits audit records to the `WalBuffer`.

---

## 3. Graceful Shutdown Protocol

Upon receiving `SIGINT` (Ctrl+C) or `SIGTERM`:
1. The shutdown watch channel (`shutdown_tx`) broadcasts the stop signal.
2. Active quoting loops terminate immediately to prevent sending stale orders.
3. In-flight `WalBuffer` records are flushed to persistent disk storage.
4. All locked linear `CollateralResource` tokens are safely returned to the `CollateralPool`.
5. The process exits cleanly with status code `0`.

---

## 4. Module Organization

```
phixum-node
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── main.rs         # Daemon entry-point and tracing subscriber setup
    ├── config.rs       # PHIXUMConfig loader and validation rules
    ├── runtime.rs      # High-priority quoting loop and risk engine
    └── tests.rs        # Runtime configuration unit tests
```
