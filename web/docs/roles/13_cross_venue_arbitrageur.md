# Role 13: Cross-Venue Arbitrageur

## 1. Executive Mandate

The **Cross-Venue Arbitrageur** detects and captures structural basis mispricings, perpetual funding rate spreads, and cross-exchange option price discrepancies across global venues.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 07: Statistical Indicators & Signals │ ◄── [Basis & Spread Detector]
              └───────────────────────┬──────────────────────┘
                                      │ (Arbitrage Signals)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 15: Quantitative Strategies Engine   │
              └───────────────────────┬──────────────────────┘
                                      │ (Simultaneous Dual-Leg Execution)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 06: Exchange Adapters (Multi-Venue)  │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Cash-and-Carry Basis Arbitrage**: Captures basis spread between spot index and dated futures / options.
- **Funding Rate Arbitrage**: Delta-neutral positioning across perpetual contracts with divergent funding yields.
- **Latency-Sensitive Arbitrage Routing**: Dispatches simultaneous execution legs with atomic cancel-on-disconnect safeguards.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Spread Indicator** | `BasisTracker` | `phixum-indicators` | Computes rolling basis and z-scored spread deviations |
| **Strategy Engine** | `CrossVenueStrategy` | `phixum-strategy` | Coordinates synchronized execution across multiple venues |
| **Exchange Adapter** | `ExchangeAdapter` | `phixum-adapters` | Universal multi-venue trading interface |
