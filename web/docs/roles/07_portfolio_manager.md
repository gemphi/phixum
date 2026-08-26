# Role 07: Portfolio Manager

## 1. Executive Mandate

The **Portfolio Manager** oversees multi-asset capital allocation, cross-margin requirements, performance attribution, and peak-to-trough drawdown controls across active options books and trading strategies.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 10: Portfolio Management Engine      │ ◄── [Portfolio & Balance Tracker]
              └───────────────────────┬──────────────────────┘
                                      │ (Capital Allocation)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 09: Quantitative Risk & Analytics    │
              └───────────────────────┬──────────────────────┘
                                      │ (Performance Ratios)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 16: Application UI & Telemetry       │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Risk-Adjusted Performance Ratios**:
  ```math
  Sharpe = (mu - r_f) / sigma
  Sortino = (mu - r_f) / sigma_downside
  Calmar = CAGR / MaxDrawdown
  ```
- **Peak-to-Trough Drawdown Analysis**:
  ```math
  MDD(T) = max_{tau in [0, T]} ( max_{t in [0, tau]} X(t) - X(tau) )
  ```
- **Cross-Margin Capital Optimization**: Dynamically balances initial margin and maintenance margin buffers across collateral accounts.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Performance Ratios** | `PerformanceRatios` | `phixum-analysis` | Computes annualized Sharpe, Sortino, and Calmar ratios |
| **Drawdown Analyzer** | `DrawdownAnalyzer` | `phixum-analysis` | Tracks peak equity and max drawdown duration |
| **Position Tracker** | `PositionTracker` | `phixum-portfolio` | Aggregates real-time asset balances and unrealized PnL |
