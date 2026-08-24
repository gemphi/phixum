# OPR-04 · Pre-Trade Risk Limits Dynamic Orchestration

## Motivation
In electronic market making, the pre-trade risk gateway acts as the final line of defense against trading system anomalies (such as "fat-finger" errors, loop bugs, or incorrect model signals). The risk gateway must evaluate every single order against safety limits—such as maximum portfolio delta, vega exposure, and available margin—prior to execution. The operational challenge is enabling dynamic updates of these limits (e.g., updating parameters as volatility changes) without restarting the trading engine, which would interrupt active quoting and cause losses.

## Industry Best Practices
1. **Linear Resource Management**: Utilizing compiler-enforced linear typing (where assets or margins cannot be duplicated or implicitly discarded) to track trading collateral.
2. **Hot-Reloadable Configurations**: Enabling risk managers to update exposure limits on the fly by reloading configurations via filesystem changes or API calls.
3. **Poisoning Isolation**: Protecting risk-state updates behind safe synchronization wrappers that preserve system health during concurrent strategy operations.

## Decisions & Justification in PHIXUM
* **Move-VM Inspired Collateral Tracking**: PHIXUM implements [phixum-risk](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-risk) which handles available margin via a custom `CollateralResource` struct. Because this struct has no `Clone` or `Copy` implementation, available margin is a linear resource that must be moved. When an order is validated, the resource is moved into the order record, preventing double-allocation:
  ```rust
  pub struct CollateralResource {
      amount_usd: f64,
      _private: (),
  }
  ```
* **Separation of Risk State**: Risk limits are loaded from configuration and can be modified. The gateway protects write access using `InfallibleMutex` structures, guaranteeing that concurrent strategy threads cannot corrupt the position tracking boundaries.
* **Environment Variable Overrides**: Risk parameters can be overridden at boot time using environment variables prefixed with `phixum_RISK_` (such as `phixum_RISK_MAX_DELTA_BTC`), allowing container-level limit enforcement in Kubernetes staging/production.

## Operational Gains
* **Zero Double-Spending of Margin**: The compiler enforces linear tracking of `CollateralResource`, eliminating risk of executing orders with non-existent margin balances.
* **Non-Disruptive Updates**: DevOps pipelines can roll out updated risk profile variables directly via configuration config-maps without restarting the main execution loop.
