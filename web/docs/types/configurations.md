---
id: configurations
title: Configurations (Parameter Nodes)
---

Configurations are static, immutable parameters pairing with active Adapters to dictate their execution parameters.

## Core Configurations

* **`DeribitConfig`**: Specifies endpoint URLs, API credentials, timeouts, and subscription channels.
* **`RiskLimits`**: Dictates hard portfolio limits (max Delta, Vega, Gamma, Theta, and notional order sizes).
* **`ExchangeConfig`**: Standard parameters for retry intervals, backoff delays, and network policies.

## Usage Pair

```rust
// Pairing a Configuration with its corresponding Adapter node
let config = DeribitConfig::from_env()?;
let adapter = DeribitAdapter::new(config, event_bus);
```
