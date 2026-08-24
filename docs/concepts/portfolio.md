# Portfolio Ledger & Margining

`phixum-portfolio` is the core accounting and risk margin subsystem of PHIXUM. It manages multi-currency cash balances, position bookkeeping across spot and derivatives, weighted average entry price updates on fills, and Initial Margin (IM) / Maintenance Margin (MM) calculations.

---

## 1. Architectural Mission & Invariant Guarantees

In multi-exchange options and perpetuals market making, position drift and miscalculated margin requirements can trigger unexpected liquidations. `phixum-portfolio` isolates cash and position state from network execution layers, enforcing strict mathematical invariants on every fill:

```
       +-------------------------------------------------------+
       |             Trade Fill Event (FillEvent)              |
       |  (InstrumentId, Side, ExecutedPrice, ExecutedQty)     |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                                                 |
         ▼                                                 ▼
  +-----------------------+                         +-----------------------+
  |    Account Ledger     |                         |   Position Tracker    |
  |  • Cash Balance       |                         |  • Signed Net Qty     |
  |  • Locked Collateral  |                         |  • Avg Entry Price    |
  |  • Deposit / Withdraw |                         |  • Realized PnL       |
  +-----------------------+                         +-----------------------+
         │                                                 │
         +------------------------+------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |             MarginCalculator Model                    |
       |  • Initial Margin (IM) = Notional * IM_Rate           |
       |  • Maintenance Margin (MM) = Notional * MM_Rate       |
       |  • Margin Call & Liquidation Threshold Trigger        |
       +-------------------------------------------------------+
```

---

## 2. Multi-Currency Cash Ledger Architecture

The `Account` struct tracks separate cash balances for each supported currency (`USD`, `BTC`, `ETH`, `USDT`, `USDC`):

| Balance Field | Description | Invariant Constraint |
| :--- | :--- | :--- |
| **`total`** | Total deposited capital + cumulative realized PnL | $\text{total} \ge 0.0$ for non-margin cash |
| **`locked`** | Margin committed to in-flight pending limit orders | $0.0 \le \text{locked} \le \text{total}$ |
| **`available`** | Free capital available to place new orders | $\text{available} = \max(0.0, \text{total} - \text{locked})$ |

### Balance State Machine:
1. **Order Creation**: When a limit order is routed, the required collateral is locked (`account.lock(&Currency::usd(), amount)`).
2. **Order Execution**: Upon fill confirmation, the locked balance is released and the net cash cost is deducted (`account.withdraw(&Currency::usd(), cost)`).
3. **Order Cancellation**: If an order is cancelled or rejected by the venue, the locked funds are unlocked immediately (`account.unlock(&Currency::usd(), amount)`).

---

## 3. Position Accounting & Side-Flip Mathematics

The `Position` struct maintains signed quantities ($Q > 0$ for Long, $Q < 0$ for Short, $Q = 0$ for Flat). On every trade fill $(q, P_{\text{fill}})$, the position mutates according to three cases:

### Case A: Position Increase (Same Side)
When adding to an existing position ($Q \ge 0, q > 0$ or $Q \le 0, q < 0$):
$$\bar{P}_{\text{new}} = \frac{|Q| \cdot \bar{P}_{\text{old}} + |q| \cdot P_{\text{fill}}}{|Q| + |q|}, \quad Q_{\text{new}} = Q + q$$
$$\text{Realized PnL is unchanged (0.0)}.$$

### Case B: Position Reduction (Partial Close, No Side Flip)
When partially closing a position ($|q| \le |Q|$ in the opposite direction):
$$\text{Realized PnL} = \begin{cases} |q| \cdot (P_{\text{fill}} - \bar{P}_{\text{old}}) & \text{if closing Long} \\ |q| \cdot (\bar{P}_{\text{old}} - P_{\text{fill}}) & \text{if closing Short} \end{cases}$$
$$Q_{\text{new}} = Q + q, \quad \bar{P}_{\text{new}} = \bar{P}_{\text{old}} \text{ (Average entry price remains unchanged).}$$

### Case C: Position Side Flip (Crosses Zero)
When an order size exceeds the open position in the opposite direction ($|q| > |Q|$):
1. **Step 1 (Close Open Position)**: Realize PnL on the entire existing quantity $|Q|$:
   $$\text{Realized PnL} = \begin{cases} |Q| \cdot (P_{\text{fill}} - \bar{P}_{\text{old}}) & \text{if Long} \\ |Q| \cdot (\bar{P}_{\text{old}} - P_{\text{fill}}) & \text{if Short} \end{cases}$$
2. **Step 2 (Open Reverse Position)**: Open a new position with remainder size $|q| - |Q|$:
   $$Q_{\text{new}} = Q + q, \quad \bar{P}_{\text{new}} = P_{\text{fill}}$$

---

## 4. Margin Engine Formulations

`MarginCalculator` evaluates collateral sufficiency across open derivative contracts:

- **Initial Margin (IM)**: Collateral required to open a new position:
  $$\text{IM} = |Q| \times P_{\text{mark}} \times \text{InitialMarginRatio}$$
- **Maintenance Margin (MM)**: Minimum equity required to prevent liquidation:
  $$\text{MM} = |Q| \times P_{\text{mark}} \times \text{MaintenanceMarginRatio}$$
- **Portfolio Equity**:
  $$\text{TotalEquity} = \text{CashBalance} + \sum_{i=1}^N \text{UnrealizedPnL}_i$$
- **Margin Health Factor**:
  $$\text{HealthFactor} = \frac{\text{TotalEquity}}{\sum_{i=1}^N \text{MM}_i}$$
  - $\text{HealthFactor} > 1.5$: Safe / Normal Operations
  - $1.0 < \text{HealthFactor} \le 1.5$: Margin Warning (Halt new order generation)
  - $\text{HealthFactor} \le 1.0$: Liquidation Trigger (Emergency close-all protocol)

---

## 5. Complete Rust Code Example

```rust
use phixum_core::Currency;
use phixum_portfolio::{Account, Position, MarginCalculator};
use phixum_model::InstrumentId;

// 1. Initialize Account with $100,000 USD
let mut account = Account::new("primary-account");
account.deposit(Currency::usd(), 100_000.0);

// 2. Open Long 2.0 BTC @ $65,000
let mut btc_pos = Position::new(InstrumentId::new("BTCUSDT".to_string()));
btc_pos.apply_fill(2.0, 65000.0);
assert_eq!(btc_pos.quantity, 2.0);
assert_eq!(btc_pos.avg_entry_price, 65000.0);

// 3. Flip side to Short 1.0 BTC @ $67,000
btc_pos.apply_fill(-3.0, 67000.0);
assert_eq!(btc_pos.quantity, -1.0);
assert_eq!(btc_pos.avg_entry_price, 67000.0);
assert_eq!(btc_pos.realized_pnl, 4000.0); // 2.0 * ($67k - $65k)

// 4. Calculate Margin
let margin_calc = MarginCalculator::new(0.10, 0.05);
let req = margin_calc.calculate_for_position(&btc_pos, 67000.0);
println!("Initial Margin: ${:.2}, Maintenance Margin: ${:.2}", req.initial_margin, req.maintenance_margin);
```
