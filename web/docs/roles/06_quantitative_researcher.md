# Role 06: Quantitative Researcher

## 1. Executive Mandate

The **Quantitative Researcher** formulates analytical pricing models, dual-number algorithmic differentiation (autodiff) frameworks, and machine learning calibration pipelines for high-dimensional options volatility manifolds.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 11: Machine Learning & Calibration   │ ◄── [Autodiff & Model Registry]
              └───────────────────────┬──────────────────────┘
                                      │ (Calibrated Vol Parameters)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 12: Options Pricing & Greeks Engine  │
              └───────────────────────┬──────────────────────┘
                                      │ (Simulated Tick Feeds)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 08: Event-Driven Backtesting Engine  │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Dual-Number Automatic Differentiation (Forward-Mode Autodiff)**:
  ```math
  f(x + epsilon) = f(x) + epsilon * f'(x), where epsilon^2 = 0
  ```
  Computes exact derivatives (Greeks) simultaneously with price in a single forward pass without numerical perturbation errors.
- **Neural & Manifold Surface Calibration**: Calibrates tensor-spline surfaces and SABR parameters via regularized loss minimization.
- **Backtesting & Monte Carlo Evaluation**: Simulates strategy performance on historical tick data with realistic latency and slippage injection.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Dual Number Autodiff** | `Dual` | `phixum-pricing` | Evaluates exact Greeks via dual-number operator overloading |
| **Vol Manifold** | `TensorVolSurface` | `phixum-pricing` | High-order continuous tensor-product surface manifold |
| **Model Registry** | `ModelRegistry` | `phixum-ml` | Version-controlled parameter storage with shadow mode testing |
