# Quantitative Strategies, Market Making & Avellaneda-Stoikov Inventory Skewing

---

## 1. Educational Definition & Foundational Theory

### What is Quantitative Market Making?
A **market maker (MM)** continuously posts two-sided limit orders (bids to buy and asks to sell) in an electronic limit order book, capturing the bid-ask spread while supplying liquidity to the venue.

### The Adverse Selection & Inventory Problem
Market makers face two core risks:
1. **Adverse Selection (Glosten & Milgrom, 1985)**: Informed traders execute against quotes right before the market moves against the market maker.
2. **Inventory Risk (Ho & Stoll, 1981)**: As trades execute randomly, the market maker accumulates a long or short position, exposing their portfolio to adverse market volatility.

### The Avellaneda-Stoikov Model (2008)
**Avellaneda and Stoikov (2008)** formalized optimal high-frequency market making as an optimal control problem under utility maximization. They derived closed-form expressions for:
- The **Reservation (Indifference) Price $r(s, q)$**: The price at which the MM is indifferent between holding current inventory $q$ vs. transacting.
- The **Optimal Half-Spread $\delta$**: The optimal bid-ask distance to maximize profit while managing fill arrival intensity.

---

## 2. Mathematical Formulations

### A. Reservation Price Derivation
For mid-price $s$, current inventory $q$, risk aversion parameter $\gamma$, annualized volatility $\sigma$, and remaining time horizon $T - t$:

$$r(s, q, t) = s - q \gamma \sigma^2 (T - t)$$

In steady-state perpetual market making ($T - t \approx 1$):
$$r(s, q) = s - q \gamma \sigma^2$$

- **When Long ($q > 0$)**: $r(s, q) < s \implies$ Quotes are skewed **downwards** (lower bid, aggressive lower ask) to encourage selling.
- **When Short ($q < 0$)**: $r(s, q) > s \implies$ Quotes are skewed **upwards** (aggressive higher bid, higher ask) to encourage buying.

### B. Optimal Half-Spread Derivation
Given order flow arrival intensity $\lambda(\delta) = A e^{-k \delta}$:

$$\delta^a + \delta^b = \gamma \sigma^2 + \frac{2}{\gamma} \ln\left(1 + \frac{\gamma}{k}\right)$$

Optimal Quote Placement:
$$P_{\text{bid}} = r(s, q) - \frac{\delta}{2}, \quad P_{\text{ask}} = r(s, q) + \frac{\delta}{2}$$

```
           [ Ingress BTC Spot Tick: S_t = $65,000.00 ]
                               │
                               ▼
   +-----------------------------------------------------------+
   | Step 1: Query Current Open Inventory Position q           |
   | • E.g., q = +5.0 BTC (Long Inventory Exposure)            |
   +-----------------------------------------------------------+
                               │
                               ▼
   +-----------------------------------------------------------+
   | Step 2: Compute Reservation / Indifference Price r(s, q)  |
   | • r(s, q) = S_t - q * gamma * sigma^2                     |
   | • For Long q: r(s, q) < S_t (Skews quotes downwards)      |
   +-----------------------------------------------------------+
                               │
                               ▼
   +-----------------------------------------------------------+
   | Step 3: Compute Optimal Half-Spread delta                 |
   | • delta = (gamma * sigma^2) + (2 / gamma) * ln(1 + gamma/k|
   +-----------------------------------------------------------+
                               │
                               ▼
   +-----------------------------------------------------------+
   | Step 4: Construct Limit Orders                            |
   | • Optimal Bid = r(s, q) - delta / 2                       |
   | • Optimal Ask = r(s, q) + delta / 2                       |
   +-----------------------------------------------------------+
                               │
                               ▼
   [ Dispatch OrderRequests to RiskGateway Gatekeeper ]
```

---

## 3. Production Strategy Architecture in Rust

```rust
use async_trait::async_trait;
use phixum_model::{InstrumentId, MarketDataTick, OrderRequest, OrderSide};
use phixum_trading::Strategy;

pub struct AvellanedaMarketMaker {
    instrument_id: InstrumentId,
    inventory: f64,
    gamma: f64,
    sigma: f64,
    half_spread_pct: f64,
}

impl AvellanedaMarketMaker {
    pub fn new(instrument_id: InstrumentId, gamma: f64, sigma: f64, half_spread_pct: f64) -> Self {
        Self {
            instrument_id,
            inventory: 0.0,
            gamma,
            sigma,
            half_spread_pct,
        }
    }
}

#[async_trait]
impl Strategy for AvellanedaMarketMaker {
    async fn on_tick(&mut self, tick: &MarketDataTick) -> Option<OrderRequest> {
        let mid = tick.price;
        // Calculate inventory-skewed reservation price
        let r = mid - (self.inventory * self.gamma * (self.sigma * self.sigma));
        let half_spread = mid * self.half_spread_pct;

        let bid_price = r - half_spread;
        let _ask_price = r + half_spread;

        Some(OrderRequest::limit(
            self.instrument_id.clone(),
            OrderSide::Buy,
            1.0,
            bid_price,
            1,
        ))
    }

    async fn on_bar(&mut self, _bar: &phixum_data::Bar) -> Option<OrderRequest> {
        None
    }
}
```

---

## 4. References & Academic Citations

1. **Avellaneda, M., & Stoikov, S. (2008)**. *High-frequency trading in a limit order book*. Quantitative Finance, 8(3), 217–224.
2. **Ho, T., & Stoll, H. R. (1981)**. *Optimal dealer pricing under transactions and return uncertainty*. Journal of Financial Economics, 9(1), 47–73.
3. **Glosten, L. R., & Milgrom, P. R. (1985)**. *Bid, ask and transaction prices in a specialist market with heterogeneously informed traders*. Journal of Financial Economics, 14(1), 71–100.
4. **Guéant, O., Tapia, C. A., & Pham, H. (2012)**. *Dealing with the inventory risk: a solution to the market making problem*. Mathematics and Financial Economics, 6(4), 259–277.
5. **Cartea, Á., Jaimungal, S., & Penalva, J. (2015)**. *Algorithmic and High-Frequency Trading*. Cambridge University Press.
