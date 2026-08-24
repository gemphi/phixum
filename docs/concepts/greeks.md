# Black-Scholes Analytical Pricing, Higher-Order Greeks & Implied Volatility

---

## 1. Educational Definition & Foundational Theory

### What is the Black-Scholes-Merton Model?
The **Black-Scholes-Merton (1973)** model is a mathematical framework for estimating the theoretical fair value of European-style options contracts. It models the price of the underlying asset as a geometric Brownian motion with constant drift and volatility:

$$dS_t = \mu S_t dt + \sigma S_t dW_t$$

Where:
- $S_t$ is the spot price of the underlying asset at time $t$.
- $\mu$ is the expected rate of return (drift).
- $\sigma$ is the instantaneous volatility of returns.
- $W_t$ is a standard Brownian motion (Wiener process).

### Why do Greeks matter in High-Frequency Trading (HFT)?
In options market making, option contracts cannot be hedged purely by matching orders. Market makers must continuously quantify their directional, non-linear, and temporal exposure to the underlying market. **The Greeks** represent the partial derivatives of the option price with respect to market parameters (spot price, volatility, time decay, interest rates).

---

## 2. Complete Mathematical Formulations & Analytical Greeks

For spot price $S$, strike price $K$, time-to-expiry in years $T$, risk-free rate $r$, and volatility $\sigma$:

$$d_1 = \frac{\ln(S / K) + \left(r + \frac{1}{2}\sigma^2\right)T}{\sigma \sqrt{T}}, \quad d_2 = d_1 - \sigma \sqrt{T}$$

### A. Closed-Form Option Pricing
- **European Call Price ($C$)**:
  $$C(S, K, T, r, \sigma) = S \cdot \Phi(d_1) - K e^{-rT} \cdot \Phi(d_2)$$
- **European Put Price ($P$)**:
  $$P(S, K, T, r, \sigma) = K e^{-rT} \cdot \Phi(-d_2) - S \cdot \Phi(-d_1)$$
- **Put-Call Parity**:
  $$C - P = S - K e^{-rT}$$

Where $\Phi(x) = \frac{1}{\sqrt{2\pi}} \int_{-\infty}^x e^{-u^2/2} du$ is the cumulative standard normal distribution function, and $\phi(x) = \Phi'(x) = \frac{1}{\sqrt{2\pi}} e^{-x^2/2}$ is the standard normal probability density function.

### B. First, Second, and Higher-Order Greeks Taxonomy

| Greek Symbol | Formal Derivative | Analytical Call Formula | Analytical Put Formula | Physical / Financial Interpretation |
| :--- | :---: | :---: | :---: | :--- |
| **Delta ($\Delta$)** | $\frac{\partial V}{\partial S}$ | $\Phi(d_1)$ | $\Phi(d_1) - 1.0$ | First-order directional sensitivity w.r.t underlying spot price. |
| **Gamma ($\Gamma$)** | $\frac{\partial^2 V}{\partial S^2}$ | $\frac{\phi(d_1)}{S \sigma \sqrt{T}}$ | $\frac{\phi(d_1)}{S \sigma \sqrt{T}}$ | Second-order curvature; rate of change of Delta per unit spot move. |
| **Vega ($\mathcal{V}$)** | $\frac{\partial V}{\partial \sigma}$ | $S \sqrt{T} \phi(d_1)$ | $S \sqrt{T} \phi(d_1)$ | Sensitivity of option price to a $1\%$ change in annualized implied volatility. |
| **Theta ($\Theta$)** | $\frac{\partial V}{\partial T}$ | $-\frac{S \sigma \phi(d_1)}{2\sqrt{T}} - r K e^{-rT} \Phi(d_2)$ | $-\frac{S \sigma \phi(d_1)}{2\sqrt{T}} + r K e^{-rT} \Phi(-d_2)$ | Temporal decay of option premium per unit of elapsed time. |
| **Rho ($\rho$)** | $\frac{\partial V}{\partial r}$ | $K T e^{-rT} \Phi(d_2)$ | $-K T e^{-rT} \Phi(-d_2)$ | Sensitivity of option fair value to shifts in the risk-free rate curve. |
| **Volga / Vomma** | $\frac{\partial^2 V}{\partial \sigma^2}$ | $\mathcal{V} \cdot \frac{d_1 d_2}{\sigma}$ | $\mathcal{V} \cdot \frac{d_1 d_2}{\sigma}$ | Second-order sensitivity of Vega w.r.t volatility; measures volatility convexity. |

---

## 3. Implied Volatility & Halley's 2nd-Order Root Finding

### The Inversion Problem
Market prices $V_{\text{market}}$ are observed in real time, but implied volatility $\sigma_{\text{implied}}$ has no closed-form algebraic inverse:

$$\text{Find } \sigma \text{ such that } f(\sigma) = V_{\text{BS}}(\sigma) - V_{\text{market}} = 0$$

### Why Newton-Raphson Fails in the Wings
Standard 1st-order Newton-Raphson solvers update $\sigma_{n+1} = \sigma_n - \frac{f(\sigma_n)}{\mathcal{V}(\sigma_n)}$. When options are far out-of-the-money (OTM), Vega $\mathcal{V} \to 0$, causing division by near-zero, step explosion, or divergence into negative volatility.

### The Halley Cubic Solution
PHIXUM implements **Halley's method (1694)** incorporating the second derivative $f''(\sigma) = \text{Volga}(\sigma)$, achieving **cubic convergence ($O(h^3)$)**:

$$\sigma_{n+1} = \sigma_n - \frac{2 f(\sigma_n) \mathcal{V}(\sigma_n)}{2 [\mathcal{V}(\sigma_n)]^2 - f(\sigma_n) \text{Volga}(\sigma_n)}$$

```
   [ Market Price V_target, Spot S, Strike K, Expiry T, Rate r ]
                                   │
                                   ▼
   +----------------------------------------------------------------+
   | Step 1: Initialize Volatility Anchor (sigma_0 = 0.25)          |
   | Set tolerance epsilon = 1e-10, max_iterations = 50             |
   +----------------------------------------------------------------+
                                   │
                                   ▼
   +----------------------------------------------------------------+
   | Step 2: Compute Price V(sigma_n), Vega, and Volga              |
   | Error f(sigma_n) = V(sigma_n) - V_target                       |
   +----------------------------------------------------------------+
                                   │
                    +--------------┴--------------+
                    │                             │
        [ |f(sigma_n)| < epsilon ]     [ |f(sigma_n)| >= epsilon ]
                    │                             │
                    ▼                             ▼
   +--------------------------------+ +-----------------------------+
   | Converged! (Average: 3.1 steps)| | Step 3: Halley Cubic Step   |
   | Return Some(sigma_converged)   | | Numerator = 2 * f * Vega    |
   | Latency: ~319 nanoseconds      | | Denom = 2*Vega^2 - f*Volga  |
   +--------------------------------+ | sigma_{n+1} = sigma_n -     |
                                      |   Numerator / Denom         |
                                      +-----------------------------+
                                                     │
                                                     +--> (Next Iteration)
```

---

## 4. Production Rust Implementation

```rust
use phixum_pricing::black_scholes::{compute_greeks, OptionInputs};

let inputs = OptionInputs {
    spot: 65000.0,
    strike: 65000.0,
    time_to_expiry: 30.0 / 365.25, // 30 Days
    risk_free_rate: 0.05,
    volatility: 0.55,
    is_call: true,
};

let greeks = compute_greeks(inputs);
println!("Theoretical Call Fair Value: ${:.2}", greeks.price);
println!("Delta: {:.3} | Gamma: {:.6} | Vega: {:.2}", greeks.delta, greeks.gamma, greeks.vega);
```

---

## 5. References & Academic Citations

1. **Black, F., & Scholes, M. (1973)**. *The Pricing of Options and Corporate Liabilities*. Journal of Political Economy, 81(3), 637–654.
2. **Merton, R. C. (1973)**. *Theory of Rational Option Pricing*. The Bell Journal of Economics and Management Science, 4(1), 141–183.
3. **Gatheral, J. (2006)**. *The Volatility Surface: A Practitioner's Guide*. John Wiley & Sons.
4. **Halley, E. (1694)**. *A New, Exact and Easie Method of Finding the Roots of Any Equations Generally, and That Without Any Previous Reduction*. Philosophical Transactions of the Royal Society of London, 18(210), 136–148.
5. **Hull, J. C. (2018)**. *Options, Futures, and Other Derivatives* (10th ed.). Pearson.
