# OPR-02 · Option Pricing & Mathematical Solver Automation

## Motivation
In options market making, pricing models and solvers compute the theoretical fair value, volatility smile, and risk sensitivities (Greeks) that dictate quoting bounds. A minor bug in the Black-Scholes mathematical implementation or an implied volatility solver convergence loop can cause mispriced quotes, leading to immediate financial losses (arbitrage by toxic flow). Automating mathematical correctness verification on every code change protects the platform against numerical drift, rounding errors, and division-by-zero panics.

## Industry Best Practices
1. **Property-Based Testing**: Instead of verifying models against hand-crafted static test inputs, industry standards use randomized property-based testing (e.g. using `proptest`) to explore the entire parameter space. This detects edge cases (such as extreme expiries or low-volatility regimes) that cause mathematical instability.
2. **Precision Auditing**: Continuously comparing fast approximations (like `f32` hot-paths) with reference double-precision exact models (`f64` floats) ensures accuracy boundary limits are maintained.
3. **Loop Divergence Verification**: Ensuring numerical solvers (Newton-Raphson, Halley method) converge under all conditions and clamp outputs to safe bounds instead of entering infinite loops or returning `NaN` values.

## Decisions & Justification in PHIXUM
The pricing library in [phixum-pricing](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-pricing) exposes generic pricing hooks:
* We implement `compute_greeks<T: BlackScholesReal>` for both `f32` (single-precision hot path) and `f64` (double-precision exact calculations).
* Proptests are configured to validate:
  - **Property 1: Put-Call Parity**: Ensuring that `call_price - put_price ≈ s*exp((b-r)*t) - k*exp(-r*t)` holds true to within $1e-3$ for random inputs.
  - **Property 2: f32 vs f64 Consistency**: Verifying that the pricing error between `f32` approximations and `f64` exact models remains below $1e-4$.
  - **Property 6: Solver Range Safety**: Guaranteeing that the Halley solver always outputs implied volatilities clamped strictly to $[1e-6, 10.0]$ and never panics under adversarial inputs.

## Operational Gains
* **Infinite Loop Prevention**: Pre-merge convergence checks ensure that the single-step Halley refinement solver converges cleanly, preventing thread-lock conditions on production quoting engines.
* **Algorithmic Confidence**: The system tests millions of input combinations automatically on each PR, eliminating the need to wait for full sandbox trading replays to verify math compiler accuracy.
