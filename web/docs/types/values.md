---
id: values
title: Values (Algebraic Invariants)
---

Values are pure, stateless algebraic data structures. They support direct, zero-allocation operations like addition and scalar multiplication, making them highly concurrent and lock-free.

## Core Values

* **`OptionGreekValues`**: Basic options risk metrics (Delta, Gamma, Vega, Theta, Rho). Supports algebraic aggregation:
  ```rust
  let net_risk = position1_greeks * qty1 + position2_greeks * qty2;
  ```
* **`PortfolioGreeks`**: Bundled aggregate risk exposures with timestamping and realized PnL.
