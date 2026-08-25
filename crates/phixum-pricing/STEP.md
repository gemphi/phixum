# Options Pricing & Implied Volatility Solver Steps (`STEP.md`)

This document outlines the sequential steps executed by the `phixum-pricing` module to compute contract Greeks and solve for implied volatility.

---

## 1. Black-Scholes Greeks Execution Steps

```
[Inputs] ➔ [1. Compute d1/d2] ➔ [2. Normal Distribution] ➔ [3. Solve Greeks] ➔ [Result]
```

1. **d1 & d2 Offsets**:
   Given spot $S$, strike $K$, TTE $T$, risk-free rate $r$, cost of carry $b$, and implied volatility $\sigma$, compute the standard normal deviations:
   $$d_1 = \frac{\ln(S/K) + (r + \sigma^2/2)T}{\sigma\sqrt{T}}, \quad d_2 = d_1 - \sigma\sqrt{T}$$
2. **Cumulative Normal Distribution (CDF) Approximations**:
   To prevent expensive integrations on the hot path, we use high-speed polynomial approximations of the error function $\text{erf}(x)$ to obtain $N(d_1)$ and $N(d_2)$ within a $1e-5$ tolerance.
3. **Solve Analytical Equations**:
   Evaluate Option Price ($P$), Delta ($\Delta$), Gamma ($\Gamma$), Vega ($\nu$), Theta ($\theta$), and Rho ($\rho$).
4. **Result Packing**:
   Compile the outputs into a thread-safe `BlackScholesGreeksResult` value.

---

## 2. Implied Volatility (IV) Solving Steps (Halley Method)

When market prices are received instead of volatility, the solver runs a third-order Halley iteration loop to back-calculate the implied volatility:

1. **Initial Guess Setup**:
   Evaluate a seed volatility using Brenner-Subrahmanyam approximation:
   $$\sigma_0 = \sqrt{\frac{2\pi}{T}} \cdot \frac{P}{S}$$
2. **Iteration Loop (Maximum 100 cycles)**:
   * Evaluate Black-Scholes Option Price ($f(\sigma_n)$) and its derivative Vega ($f'(\sigma_n) = \nu$).
   * Evaluate Volga ($f''(\sigma_n) = \frac{\nu d_1 d_2}{\sigma_n}$), the second derivative of price with respect to vol.
   * Update volatility guess using Halley's third-order correction:
     $$\sigma_{n+1} = \sigma_n - \frac{f(\sigma_n) - P}{\nu - \frac{(f(\sigma_n) - P) \cdot d_1 d_2}{2\sigma_n}}$$
3. **Convergence Epsilon Verification**:
   If $|f(\sigma_{n+1}) - P| < 10^{-6}$, stop and return $\sigma_{n+1}$.
4. **Fallback Mechanism**:
   If Halley's method experiences local divergence (e.g. division by zero Volga), the solver immediately falls back on safe, bounded Newton-Raphson bisections.
