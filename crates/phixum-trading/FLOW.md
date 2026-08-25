# `phixum-trading`: Strategy Execution Lifecycle & Slicing Flow

This document details the event dispatching sequence, tick/bar event loop, and algorithmic parent-child slicing workflow executed within `phixum-trading`.

---

## 1. Strategy Event Dispatch Lifecycle

```
           [ Ingress Event: MarketDataTick / Bar ]
                              │
                              ▼
   +-----------------------------------------------------------+
   | Step 1: Strategy Ingress Dispatch                         |
   | • Asynchronously route tick to on_tick(&tick)             |
   | • Asynchronously route bar to on_bar(&bar)                |
   +-----------------------------------------------------------+
                              │
                              ▼
   +-----------------------------------------------------------+
   | Step 2: Signal & Analytical Calculation                   |
   | • Update indicators (EMA, MACD, ATR, RSI, Bollinger)      |
   | • Compute reservation price & inventory skew              |
   | • Evaluate entry/exit conditions                          |
   +-----------------------------------------------------------+
                              │
               +--------------┴--------------+
               │                             │
       [ Signal Generated ]           [ No Signal ]
               │                             │
               ▼                             ▼
   +---------------------------+       +-----------+
   | Step 3: Order Slicing     |       | Do Nothing|
   | • TWAP / Iceberg Slicing  |       +-----------+
   | • Generate Child Orders   |
   +---------------------------+
               │
               ▼
   +-----------------------------------------------------------+
   | Step 4: Dispatch OrderRequest to Risk Gateway             |
   +-----------------------------------------------------------+
```

---

## 2. TWAP Parent-Child Slicing State Machine

```
[ IDLE ] ──(start_twap)──> [ ACTIVE_SLICING ] ──(slice_filled)──> [ NEXT_INTERVAL ]
                                    │                                    │
                            (all slices filled)                    (time elapsed)
                                    │                                    │
                                    ▼                                    ▼
                              [ COMPLETED ]                    [ ACTIVE_SLICING ]
```

---

## 3. Academic References & Citations

1. **Avellaneda, M., & Stoikov, S. (2008)**. *High-frequency trading in a limit order book*. Quantitative Finance, 8(3), 217–224.
2. **Almgren, R., & Chriss, N. (2000)**. *Optimal execution of portfolio transactions*. Journal of Risk, 3(2), 5–40.
