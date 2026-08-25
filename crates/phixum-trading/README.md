# `phixum-trading`: Strategy Framework & Algorithmic Execution Engines

`phixum-trading` provides the unified high-frequency strategy framework, Avellaneda-Stoikov market making algorithms, and execution slicers (TWAP, VWAP, Iceberg) for PHIXUM.

---

## 1. Educational Definition & Foundational Theory

### What is Algorithmic Execution & Market Making?
In electronic trading, algorithms serve two core functions:
1. **Alpha & Market Making**: Making decisions on when and where to place limit orders to capture liquidity premiums and statistical mispricings.
2. **Execution Slicing (TWAP / VWAP / Iceberg)**: Breaking large parent institutional orders into smaller child orders over time or volume buckets to minimize market impact (Kyle, 1985; Almgren & Chriss, 2000).

### The Avellaneda-Stoikov (2008) Market Making Model
Avellaneda and Stoikov formulated high-frequency market making as an optimal stochastic control problem. The model determines:
- **Reservation (Indifference) Price $r(s, q)$**: The price where the MM is indifferent between holding current inventory $q$ vs trading:
  $$r(s, q) = s - q \gamma \sigma^2$$
- **Optimal Bid-Ask Quoting Distance $\delta$**:
  $$\delta^a + \delta^b = \gamma \sigma^2 + \frac{2}{\gamma} \ln\left(1 + \frac{\gamma}{k}\right)$$

---

## 2. Algorithmic Slicers Formulation

### A. Time-Weighted Average Price (TWAP)
A parent order of size $Q$ over total time $T$ divided into $N$ equal time intervals $\Delta t = T / N$:

$$\text{Child Quantity } q_i = \frac{Q}{N} \quad (\forall i \in [1, N])$$

```
     [ Parent Order: Buy 10.0 BTC over 5 intervals ]
                           │
                           ▼
     +---------------------------------------------+
     | TWAP Slicer Engine                          |
     | • Total Quantity: 10.0 BTC                  |
     | • Number of Slices: 5                       |
     | • Slice Size: 2.0 BTC                       |
     +---------------------------------------------+
                           │
            +--------------+--------------+
            │              │              │
        (Tick t=0)     (Tick t=1)     (Tick t=2) ...
            │              │              │
            ▼              ▼              ▼
       [ Child #1 ]   [ Child #2 ]   [ Child #3 ]
       [ 2.0 BTC  ]   [ 2.0 BTC  ]   [ 2.0 BTC  ]
```

### B. Iceberg Order Execution
Hides the true order size by maintaining a visible display size $Q_{\text{visible}} \ll Q_{\text{total}}$, replenishing display quantity as fills occur.

---

## 3. Production Rust Implementation

```rust
use phixum_model::{InstrumentId, OrderSide};
use phixum_trading::{TwapExecutor, IcebergExecutor};

// 1. Initialize TWAP: Slice 10 BTC into 5 child slices
let instrument = InstrumentId::new("BTC-PERP".to_string());
let mut twap = TwapExecutor::new(instrument.clone(), OrderSide::Buy, 10.0, 5);

while let Some(slice) = twap.next_slice(65000.0) {
    println!("TWAP Child Slice: {} BTC @ ${:.2}", slice.quantity, slice.price);
}

// 2. Initialize Iceberg: Total 50 BTC with 5 BTC visible display
let mut iceberg = IcebergExecutor::new(instrument, OrderSide::Buy, 50.0, 5.0, 64950.0);
while let Some(visible_slice) = iceberg.next_visible_slice() {
    println!("Iceberg Visible Slice: {} BTC", visible_slice.quantity);
}
```

---

## 4. Academic References & Citations

1. **Avellaneda, M., & Stoikov, S. (2008)**. *High-frequency trading in a limit order book*. Quantitative Finance, 8(3), 217–224.
2. **Almgren, R., & Chriss, N. (2000)**. *Optimal execution of portfolio transactions*. Journal of Risk, 3(2), 5–40.
3. **Kyle, A. S. (1985)**. *Continuous Auctions and Informed Trader*. Econometrica, 53(6), 1315–1335.
4. **Cartea, Á., Jaimungal, S., & Penalva, J. (2015)**. *Algorithmic and High-Frequency Trading*. Cambridge University Press.
