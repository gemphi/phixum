# `phixum-portfolio`: Multi-Currency Accounting, Position Ledger & Margining

`phixum-portfolio` is an institutional-grade, multi-currency double-entry accounting ledger, real-time position tracker, and cross-margining system for PHIXUM.

---

## 1. Educational Definition & Accounting Foundations

### What is Real-Time Portfolio Accounting?
In quantitative finance, portfolio management tracks the dynamic allocation of assets, real-time unrealized PnL based on mark prices, realized PnL on executed trades, and maintenance margin requirements to prevent liquidation.

### Initial vs. Maintenance Margin
- **Initial Margin (IM)**: The minimum collateral required to open a new leveraged position:
  $$\text{Initial Margin} = \frac{\text{Notional Value}}{\text{Leverage}} = \text{Position Size} \times \text{Entry Price} \times \text{Initial Margin Rate}$$
- **Maintenance Margin (MM)**: The minimum balance required to keep the position open without triggering exchange liquidation:
  $$\text{Maintenance Margin} = \text{Notional Value} \times \text{Maintenance Margin Rate}$$
- **Margin Health Ratio**:
  $$\text{Margin Health} = \frac{\text{Total Equity}}{\text{Maintenance Margin}} > 1.0 \quad (\text{Liquidation if } \le 1.0)$$

---

## 2. Invariant Double-Entry Ledger Equations

For any sequence of fills $F_1, F_2, \dots, F_k$:

$$\Delta \text{Realized PnL} = \sum_{\text{closed fills}} \left( P_{\text{exit}} - P_{\text{entry}} \right) \times \text{Quantity}_{\text{closed}} \times \text{Direction}$$

$$\text{Unrealized PnL}(t) = \left( P_{\text{mark}}(t) - P_{\text{avg\_entry}} \right) \times \text{CurrentPositionQuantity} \times \text{Direction}$$

$$\text{Total Account Equity}(t) = \text{Cash Balance} + \text{Realized PnL} + \text{Unrealized PnL}(t)$$

```
               [ Trade Execution Fill Ingress ]
                              │
                              ▼
    +---------------------------------------------------+
    | Update Position Ledger                            |
    | • Long / Short Netting                            |
    | • VWAP Entry Price Recalculation                  |
    +---------------------------------------------------+
                              │
               +--------------┴--------------+
               │                             │
     [ Increasing Position ]       [ Decreasing Position ]
               │                             │
               ▼                             ▼
    +-----------------------+     +-----------------------+
    | Add to Position Size  |     | Realize PnL           |
    | Compute new VWAP      |     | Credit/Debit Cash     |
    +-----------------------+     +-----------------------+
                              │
                              ▼
    +---------------------------------------------------+
    | Recalculate Margin Requirements                   |
    | • Initial Margin: Position * Mark / Leverage      |
    | • Maintenance Margin: Position * Mark * MMRate    |
    | • Assert Margin Health > 1.0                      |
    +---------------------------------------------------+
```

---

## 3. Production Rust Implementation

```rust
use phixum_model::InstrumentId;
use phixum_portfolio::{MarginCalculator, PositionTracker};

// 1. Initialize 10x Leveraged Margin Calculator (IM=10%, MM=5%)
let margin_calc = MarginCalculator::new(0.10, 0.05);

let notional = 65_000.0; // 1.0 BTC @ $65,000
let im = margin_calc.calculate_initial_margin(notional);
let mm = margin_calc.calculate_maintenance_margin(notional);

println!("Required Initial Margin: ${:.2}", im);
println!("Required Maintenance Margin: ${:.2}", mm);

// 2. Track Position Executions & Realized PnL
let mut tracker = PositionTracker::new(InstrumentId::new("BTCUSDT".to_string()));
tracker.update(1.0, 60000.0); // Buy 1.0 @ $60,000
tracker.update(-0.5, 65000.0); // Sell 0.5 @ $65,000 (+ $2,500 Realized PnL)

println!("Current Net Position: {} BTC", tracker.quantity());
```

---

## 4. Academic References & Citations

1. **Jorion, P. (2006)**. *Value at Risk: The New Benchmark for Managing Financial Risk* (3rd ed.). McGraw-Hill.
2. **Hull, J. C. (2018)**. *Options, Futures, and Other Derivatives*. Pearson.
3. **Basel Committee on Banking Supervision (2019)**. *Margin requirements for non-centrally cleared derivatives*. Bank for International Settlements (BIS).
