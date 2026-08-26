# Quantitative Strategy & Market Making Architecture (`JOB.md`)

Maps the specific algorithmic targets, invariants, and responsibilities of **Role 01: Options Market Maker** and **Role 03: Delta-Neutral Hedger** within the `phixum-strategy` crate.

---

## 1. Targeted Role Invariants

* **Role 01: Options Market Maker & Role 03: Delta-Neutral Hedger**:
  * *Codebase Ownership*: `phixum-strategy` and associated execution loops.
  * *Mastery Proofs*: Real-time two-sided quote generators (`QuoteEngine`), dynamic inventory skew handlers, and parallel Block-STM Greeks aggregators.

---

## 2. Daily Engineering Routine (Dailies)

```text
08:30 (Spread Audit) ──► 10:30 (Inventory Skew Calibration) ──► 15:30 (Delta Rebalance Band Tuning)
```

* **08:30 - Spread & Liquidity Audit**: Verify bid/ask spread widths across active option strikes relative to volatility surface movements.
* **10:30 - Inventory Skew Calibration**: Adjust inventory aversion parameter $\gamma$ to incentivize rebalancing order flow.
* **15:30 - Delta Band Tuning**: Calibrate underlying hedging bands $\pm \delta_{\text{threshold}}$ to balance hedging variance against taker fee slippage.

---

## 3. Core Crate Implementation Tasks

* **Two-Sided Quoting**: Implement analytical quote generation incorporating theoretical pricing and inventory skew penalties.
* **Asymptotic Delta Hedging**: Dispatches automated spot / perps rebalancing when portfolio net delta breaches configurable bands.
* **Block-STM Multi-Threading**: Parallelizes option portfolio valuation across Rayon worker threads.
