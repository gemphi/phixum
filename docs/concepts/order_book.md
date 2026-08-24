# Limit Order Book (LOB) Dynamics, Microstructure & Order Flow Imbalance

---

## 1. Educational Definition & Foundational Theory

### What is a Limit Order Book (LOB)?
A **Limit Order Book (LOB)** is a deterministic data structure maintained by an electronic exchange that aggregates unmatched limit orders organized by price level and time priority (FIFO).

### What is Order Flow Imbalance (OFI)?
**Order Flow Imbalance (Cont, Kukanov & Stoikov, 2014)** measures the net supply and demand pressure arriving at the best bid and ask queues over a discrete time window $\Delta t$. It directly drives short-term price moves (price impact) at high frequencies.

---

## 2. Mathematical Formulations & Microstructure Metrics

### A. Order Book Imbalance (OBI)
Static volume balance at the top of the book:

$$\text{OBI} = \frac{V_{\text{bid}} - V_{\text{ask}}}{V_{\text{bid}} + V_{\text{ask}}} \in [-1.0, 1.0]$$

### B. Volume-Weighted Micro-Price ($P_{\text{micro}}$)
The probability-adjusted expected mid-price before the next tick:

$$P_{\text{micro}} = \frac{V_{\text{bid}} \cdot P_{\text{ask}} + V_{\text{ask}} \cdot P_{\text{bid}}}{V_{\text{bid}} + V_{\text{ask}}}$$

### C. Dynamic Order Flow Imbalance (OFI Formulation)
Between timestamps $t_{n-1}$ and $t_n$:

$$\text{OFI}_n = \Delta V_{\text{bid}} - \Delta V_{\text{ask}}$$

Where:
$$\Delta V_{\text{bid}} = \begin{cases} V_{\text{bid}}(t_n) & \text{if } P_{\text{bid}}(t_n) > P_{\text{bid}}(t_{n-1}) \\ V_{\text{bid}}(t_n) - V_{\text{bid}}(t_{n-1}) & \text{if } P_{\text{bid}}(t_n) = P_{\text{bid}}(t_{n-1}) \\ -V_{\text{bid}}(t_{n-1}) & \text{if } P_{\text{bid}}(t_n) < P_{\text{bid}}(t_{n-1}) \end{cases}$$

$$\Delta V_{\text{ask}} = \begin{cases} -V_{\text{ask}}(t_{n-1}) & \text{if } P_{\text{ask}}(t_n) > P_{\text{ask}}(t_{n-1}) \\ V_{\text{ask}}(t_n) - V_{\text{ask}}(t_{n-1}) & \text{if } P_{\text{ask}}(t_n) = P_{\text{ask}}(t_{n-1}) \\ V_{\text{ask}}(t_n) & \text{if } P_{\text{ask}}(t_n) < P_{\text{ask}}(t_{n-1}) \end{cases}$$

---

## 3. Production Ingress & Sorted B-Tree Maintenance

```
           [ Exchange WebSocket Depth Stream ]
                          │
                          │  (Price, Size, Side)
                          ▼
            +----------------------------+
            |    Parse & Validate Tick   |
            +----------------------------+
                          │
            +-------------┴-------------+
            |                           |
     [ Size > 0.0 ]              [ Size == 0.0 ]
            |                           |
            ▼                           ▼
  +--------------------+      +--------------------+
  |  Insert / Update   |      |   Delete Price     |
  |  BTreeMap Level    |      |   Level from Book  |
  +--------------------+      +--------------------+
            |                           |
            +-------------┬-------------+
                          │
                          ▼
            +----------------------------+
            |   Recalculate Top-of-Book  |
            |   • Best Bid & Best Ask    |
            |   • Micro-Price & OFI      |
            +----------------------------+
```

---

## 4. References & Academic Citations

1. **Cont, R., Kukanov, A., & Stoikov, S. (2014)**. *The Price Impact of Order Book Events*. Journal of Financial Econometrics, 12(1), 47–88.
2. **Kyle, A. S. (1985)**. *Continuous Auctions and Informed Trader*. Econometrica, 53(6), 1315–1335.
3. **Biais, B., Hillion, P., & Spatt, C. (1995)**. *An empirical analysis of the limit order book and the order flow in the Paris Bourse*. The Journal of Finance, 50(5), 1655–1689.
4. **Bouchaud, J. P., Mézard, M., & Potters, M. (2002)**. *Statistical properties of stock order books: empirical results and models*. Quantitative Finance, 2(4), 251–256.
