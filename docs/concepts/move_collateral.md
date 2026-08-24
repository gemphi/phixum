# Linear Collateral & Diem Move Resource Safety Model

---

## 1. Educational Definition & Foundational Theory

### What is Linear Resource Typing (Move Model)?
In programming language theory, **linear logic (Girard, 1987)** and **substructural type systems** enforce that a value must be used *exactly once* — it can neither be duplicated (copied) nor silently dropped (forgotten). 

The **Diem Move Language (Blackshear et al., 2019)** introduced linear asset typing for blockchain smart contracts to model scarcity: digital money and collateral assets are represented as first-class *resources* that cannot be cloned or double-spent.

### Why do Linear Types matter in Trading Engines?
In conventional high-frequency execution engines, account balances and margin collateral are stored as mutable floating-point numbers (`f64`). Under high concurrent event rates across asynchronous tasks, race conditions, memory leaks, and logic errors can cause:
1. **Double-Allocation**: The same $10,000 collateral being pledged to multiple simultaneous limit orders.
2. **Silent Collateral Leakage**: An in-flight cancelled order failing to release its locked margin back to the active balance.

PHIXUM brings Diem Move's linear safety guarantees directly into Rust: collateral is wrapped inside a `CollateralResource` struct that **does NOT implement `Copy` or `Clone`**.

---

## 2. Formal Invariant Guarantees & Lifecycle State Machine

```
              +------------------------------------------+
              |              CollateralPool              |
              |  • Holds Master Reserves ($1,000,000.0)  |
              +------------------------------------------+
                                   │
                                   │  pool.withdraw(162_500.0)
                                   ▼
              +------------------------------------------+
              |           CollateralResource             |
              |  • Linear Move Semantics (No Copy/Clone) |
              |  • Exactly one owner in memory           |
              +------------------------------------------+
                                   │
                                   │  validate_order(&order, resource)
                                   ▼
              +------------------------------------------+
              |         Locked in RiskGateway            |
              |  • Bound to ClientOrderId Nonce          |
              +------------------------------------------+
                                   │
                    +--------------┴--------------+
                    │                             │
         [ Order Fills at Venue ]      [ Order Cancelled / Rejected ]
                    │                             │
                    ▼                             ▼
     +-----------------------------+ +-----------------------------+
     | Settle Position             | | Return to Master Pool       |
     | • Consume CollateralResource| | • resource.deposit(pool)    |
     | • Commit to Position Margin | | • Restores Available Balance|
     +-----------------------------+ +-----------------------------+
```

### Invariant Theorem:
For any set of $M$ active in-flight orders at any discrete timestamp $t$:

$$\sum_{i=1}^M \text{Resource}_i.\text{amount}() + \text{Pool}.\text{available}() = \text{TotalAccountReserves} \quad (\forall t \ge 0)$$

Proof: Because `CollateralResource` cannot be cloned, split without conserving sum, or dropped without explicit handler invocation, the conservation of collateral is a compile-time and runtime invariant.

---

## 3. Production Rust API Architecture

```rust
use phixum_risk::{CollateralPool, CollateralResource};

// 1. Initialize master reserve pool
let mut pool = CollateralPool::new(1_000_000.0);

// 2. Withdraw exact margin token for outbound order
let mut resource = pool.withdraw(65_000.0).expect("sufficient collateral");

// 3. Splitting preserves conservation of amount
let sub_resource = resource.split(20_000.0).expect("valid split");
assert_eq!(resource.amount(), 45_000.0);
assert_eq!(sub_resource.amount(), 20_000.0);

// 4. Return sub_resource back to pool
pool.deposit(sub_resource);
assert_eq!(pool.available(), 980_000.0);
```

---

## 4. References & Academic Citations

1. **Blackshear, S., Cheng, E., Dill, D. L., Gao, V., Maurer, B., Nowacki, T., Pott, A., Qadeer, S., Rain, D. L., Zhou, S., & Zakian, T. (2019)**. *Move: A Language With Programmable Resources*. Diem Association Technical Report.
2. **Girard, J. Y. (1987)**. *Linear Logic*. Theoretical Computer Science, 50(1), 1–101.
3. **Wadler, P. (1990)**. *Linear types can change the world!* In Programming Concepts and Methods (pp. 347–359). North-Holland.
4. **Matsakis, N. D., & Klock, F. S. (2014)**. *The Rust Language*. ACM SIGAda Ada Letters, 34(3), 103–104.
