---
id: risk-management
title: Risk Management
---

Enforces hard safety and margin boundaries on all trading streams:

* **Risk Gateway**: Pre-trade limits cascade validating Delta, Vega, Gamma, and Theta boundaries.
* **Linear Resource Types**: Tracks margins using non-copyable `CollateralResource` structures to prevent double-spending or collateral leakage at compile time.
