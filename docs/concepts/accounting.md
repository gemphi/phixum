# Account Bookkeeping, Cash Ledger & Realized/Unrealized PnL

PHIXUM maintains exact multi-currency cash balances, locks collateral for in-flight limit orders, updates average entry prices, and computes realized and unrealized marked-to-market PnL across spot, perpetuals, and options positions.

---

## 1. Accounting Lifecycle & Balance Locking

```
               [ Available Cash Balance: $100,000.00 ]
                                 │
                                 │  1. Submit Limit Order ($20,000.00)
                                 ▼
   +-------------------------------------------------------------+
   | Account Cash State:                                         |
   | • Total Balance    : $100,000.00                            |
   | • Locked Balance   : $ 20,000.00 (In-Flight Collateral)     |
   | • Available Balance: $ 80,000.00                            |
   +-------------------------------------------------------------+
                                 │
                  +--------------┴--------------+
                  │                             │
        [ Order Filled at Venue ]     [ Order Cancelled / Rejected ]
                  │                             │
                  ▼                             ▼
   +-----------------------------+ +-----------------------------+
   | 2A. Settle Position Margin  | | 2B. Unlock Cash Balance     |
   | • Deduct $20,000 Cash Cost  | | • Locked: $0.00             |
   | • Commit to Position Margin | | • Available: $100,000.00    |
   | • New Cash: $80,000.00      | +-----------------------------+
   +-----------------------------+
```

---

## 2. Position Accounting & Side-Flip Mathematics

The `Position` struct manages position mutations via signed quantity updates:

### A. Position Increase (Same Side)
When increasing an existing position in the same direction ($Q > 0, q > 0$ or $Q < 0, q < 0$):
$$\bar{P}_{\text{new}} = \frac{|Q| \cdot \bar{P}_{\text{old}} + |q| \cdot P_{\text{fill}}}{|Q| + |q|}, \quad Q_{\text{new}} = Q + q$$

### B. Position Reduction (Partial Close, No Side Flip)
When reducing a position without flipping side ($|q| \le |Q|$):
$$\text{Realized PnL} = \begin{cases} |q| \cdot (P_{\text{fill}} - \bar{P}_{\text{old}}) & \text{if Long} \\ |q| \cdot (\bar{P}_{\text{old}} - P_{\text{fill}}) & \text{if Short} \end{cases}$$
$$Q_{\text{new}} = Q + q, \quad \bar{P}_{\text{new}} = \bar{P}_{\text{old}} \text{ (Average entry price remains unchanged).}$$

### C. Position Side Flip (Cross Zero)
When an execution flips a long position to short, or a short position to long ($|q| > |Q|$):
1. **Step 1**: Close the open position $|Q|$ completely and realize PnL at $P_{\text{fill}}$:
   $$\text{Realized PnL} = \begin{cases} |Q| \cdot (P_{\text{fill}} - \bar{P}_{\text{old}}) & \text{if Long} \\ |Q| \cdot (\bar{P}_{\text{old}} - P_{\text{fill}}) & \text{if Short} \end{cases}$$
2. **Step 2**: Open a new position of size $(|q| - |Q|)$ in the opposite direction with average entry price $\bar{P}_{\text{new}} = P_{\text{fill}}$.

---

## 3. Marked-to-Market Unrealized PnL Calculation

For current market mark price $P_{\text{mark}}$:

$$\text{Unrealized PnL} = \begin{cases} Q \cdot (P_{\text{mark}} - \bar{P}) & \text{if } Q > 0 \text{ (Long)} \\ |Q| \cdot (\bar{P} - P_{\text{mark}}) & \text{if } Q < 0 \text{ (Short)} \\ 0.0 & \text{if } Q = 0 \text{ (Flat)} \end{cases}$$
