# `phixum-risk`: Pre-Trade Risk Gateway & Linear Collateral Subsystem

`phixum-risk` provides deterministic, sub-microsecond pre-trade risk gating, position tracking, and formal linear collateral safety inspired by the **Diem Move Resource Model (Blackshear et al., 2019)**.

---

## 1. Educational Definition & Linear Asset Theory

### What is Pre-Trade Risk Control?
In automated electronic trading, **pre-trade risk control** acts as a hard gatekeeper between the algorithmic strategy engine and the exchange gateways. Every order must be synchronously validated against multi-level limits (fat-finger checks, maximum order notional, account concentration, margin coverage) before a single network packet is transmitted to an exchange.

### The Move Linear Resource Model
In traditional execution engines, balances and collateral are tracked via mutable floats (`f64`). Concurrency races and logic bugs can cause double-pledging of collateral or leaking margin on unhandled rejections.

`phixum-risk` implements **substructural linear types (Girard, 1987)** in Rust:
1. Collateral is encapsulated in a `CollateralResource` that **does NOT implement `Copy` or `Clone`**.
2. Collateral can only be created by withdrawing from a `CollateralPool`, and can only be destroyed by being settled on an executed fill or returned to the pool.
3. Collateral can be split into sub-resources or merged, conserving the sum exactly:
   $$\text{Resource}_{\text{split1}} + \text{Resource}_{\text{split2}} \equiv \text{Resource}_{\text{original}}$$

---

## 2. Invariant Conservation Theorem

```
               +-------------------------------------------+
               |               CollateralPool              |
               |  • Total Reserve Balance ($1,000,000.0)   |
               |  • Available Free Balance ($837,500.0)    |
               +-------------------------------------------+
                                     │
                                     │  withdraw(162_500.0)
                                     ▼
               +-------------------------------------------+
               |            CollateralResource             |
               |  • Linear semantics (Move only)           |
               |  • Single ownership in memory             |
               +-------------------------------------------+
                                     │
                                     │  validate_order(&order, resource)
                                     ▼
               +-------------------------------------------+
               |            RiskGateway Ingress            |
               |  • Validates Notional <= MaxNotional      |
               |  • Validates Price & Quantity > 0         |
               |  • Locks Collateral to ClientOrderId      |
               +-------------------------------------------+
                                     │
                      +--------------┴--------------+
                      │                             │
           [ Order Fills at Exchange ]    [ Order Cancelled / Rejected ]
                      │                             │
                      ▼                             ▼
       +-----------------------------+ +-----------------------------+
       | Settle Position             | | Return Collateral to Pool   |
       | • Consume CollateralResource| | • resource.deposit(pool)    |
       | • Commit to Position Margin | | • Restores Available Balance|
       +-----------------------------+ +-----------------------------+
```

### Invariant Equation:
For $N$ active in-flight orders at any discrete instant $t$:

$$\sum_{i=1}^N \text{CollateralResource}_i.\text{amount}() + \text{CollateralPool}.\text{available}() = \text{TotalAccountEquity} \quad (\forall t \ge 0)$$

---

## 3. Production Rust Code Examples

```rust
use phixum_model::{InstrumentId, OrderRequest, OrderSide};
use phixum_risk::{CollateralPool, RiskGateway, RiskLimits};

// 1. Configure Risk Limits
let limits = RiskLimits::new(100_000.0, 10.0, 500_000.0);
let mut pool = CollateralPool::new(1_000_000.0);
let mut gateway = RiskGateway::new(limits);

// 2. Withdraw Linear Collateral Token
let collateral = pool.withdraw(65_000.0).expect("available capital");

// 3. Construct Order: 1.0 BTC Limit Buy @ $65,000.00
let order = OrderRequest::limit(
    InstrumentId::new("BTC-USD".to_string()),
    OrderSide::Buy,
    1.0,
    65000.0,
    1,
);

// 4. Validate through Pre-Trade Risk Gatekeeper
match gateway.validate_order(&order, collateral) {
    Ok(valid_order) => println!("Order validated successfully: {:?}", valid_order),
    Err((err, returned_collateral)) => {
        eprintln!("Risk Rejection: {:?}", err);
        // Collateral is safely returned and deposited back to pool
        pool.deposit(returned_collateral);
    }
}
```

---

## 4. Academic References & Citations

1. **Blackshear, S., et al. (2019)**. *Move: A Language With Programmable Resources*. Diem Association Technical Report.
2. **Girard, J. Y. (1987)**. *Linear Logic*. Theoretical Computer Science, 50(1), 1–101.
3. **Wadler, P. (1990)**. *Linear types can change the world!* In Programming Concepts and Methods (pp. 347–359). North-Holland.
4. **Hasbrouck, J. (2007)**. *Empirical Market Microstructure: The Institutions, the Economics, and the Econometrics*. Oxford University Press.
