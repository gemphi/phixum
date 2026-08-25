# `phixum-portfolio`: Position Settlement & Margining Data Flow

This document details the trade fill reconciliation pipeline, position netting state transitions, and real-time margin risk assessment executed within `phixum-portfolio`.

---

## 1. Trade Fill Reconciliation Pipeline

```
           [ Ingress Event: ExecutionFill (Qty, Price, Side) ]
                                    │
                                    ▼
       +---------------------------------------------------------+
       | Step 1: Query Current Open Position for Instrument      |
       | • Current Qty: q_0, Current Average Entry Price: P_entry|
       +---------------------------------------------------------+
                                    │
                     +--------------┴--------------+
                     │                             │
          [ Sign(Fill) == Sign(q_0) ]   [ Sign(Fill) != Sign(q_0) ]
          (Increasing Position)         (Closing / Flipping Position)
                     │                             │
                     ▼                             ▼
       +----------------------------+ +----------------------------+
       | Step 2A: Update VWAP Entry | | Step 2B: Realize PnL       |
       | P_new = (q_0*P_0 + Q*P)    | | RealizedPnL = Q_closed *   |
       |         / (q_0 + Q)        | |   (P_exit - P_entry) * Side|
       | q_new = q_0 + Q            | | Update Account Cash Ledger |
       +----------------------------+ +----------------------------+
                                    │
                                    ▼
       +---------------------------------------------------------+
       | Step 3: Recalculate Portfolio Margin Requirements       |
       | • Initial Margin = |q_new| * P_mark * IM_Rate           |
       | • Maintenance Margin = |q_new| * P_mark * MM_Rate       |
       | • Free Margin = Total Equity - Initial Margin           |
       +---------------------------------------------------------+
                                    │
                                    ▼
       +---------------------------------------------------------+
       | Step 4: Dispatch PortfolioState Event to Risk Engine    |
       +---------------------------------------------------------+
```

---

## 2. Invariant Conservation & Double-Entry Balance

- **Zero-Sum PnL Conservation**: The sum of realized cash changes plus open unrealized PnL strictly equals portfolio equity changes minus net external deposits.
- **Atomic State Updates**: All position and balance mutations occur in memory with immediate consistency guarantees.

---

## 3. Academic References & Citations

1. **Jorion, P. (2006)**. *Value at Risk: The New Benchmark for Managing Financial Risk*. McGraw-Hill.
2. **Hull, J. C. (2018)**. *Options, Futures, and Other Derivatives*. Pearson.
