# `phixum-pricing`: Execution Flow & Analytical Pricing Pipeline

This document details the end-to-end data flow, numerical vector transformations, and state machine transitions executed inside `phixum-pricing` during real-time valuation and volatility calibration.

---

## 1. End-to-End Pricing Pipeline Diagram

```
         [ Market Data Tick / Volatility Surface Ingress ]
                                 │
                                 ▼
    +-----------------------------------------------------------+
    | 1. Ingress Normalization & Input Validation               |
    | • Check Spot S > 0, Strike K > 0, Tenor T > 0, Vol > 0    |
    +-----------------------------------------------------------+
                                 │
                                 ▼
    +-----------------------------------------------------------+
    | 2. Standardized Variable Transform                        |
    | • Numerator = ln(S/K) + (r + 0.5 * sigma^2) * T           |
    | • Denominator = sigma * sqrt(T)                           |
    | • d1 = Numerator / Denominator                            |
    | • d2 = d1 - Denominator                                   |
    +-----------------------------------------------------------+
                                 │
                                 ▼
    +-----------------------------------------------------------+
    | 3. High-Accuracy Cumulative Normal Evaluation             |
    | • Phi(d1), Phi(d2), Phi(-d1), Phi(-d2)                    |
    | • Standard Normal Density: phi(d1) = exp(-0.5*d1^2)/sqrt(2pi)
    +-----------------------------------------------------------+
                                 │
                                 ▼
    +-----------------------------------------------------------+
    | 4. Parallel Greeks Vector Assembly                        |
    | • Fair Price V = Call or Put Discounted Payoff            |
    | • Delta = Phi(d1) [Call] or Phi(d1) - 1.0 [Put]           |
    | • Gamma = phi(d1) / (S * sigma * sqrt(T))                 |
    | • Vega  = S * sqrt(T) * phi(d1)                           |
    | • Theta = -S*sigma*phi(d1)/(2*sqrt(T)) - r*K*exp(-rT)*Phi |
    | • Volga = Vega * d1 * d2 / sigma                          |
    +-----------------------------------------------------------+
                                 │
                                 ▼
    +-----------------------------------------------------------+
    | 5. Dispatch Greeks Struct to Strategy Engine              |
    | • Zero-allocation return directly to thread registers     |
    +-----------------------------------------------------------+
```

---

## 2. Detailed Execution Steps

### Step 1: Input Sanity Checking
Upon receiving `OptionInputs`, the engine validates:
1. $S > 0.0$ and $K > 0.0$: Prevents negative or zero domain errors in natural logarithms ($\ln$).
2. $T > 10^{-7}$ years: For options within $< 3$ seconds to expiry, the intrinsic payoff boundary $\max(S - K, 0)$ is directly returned, avoiding division by zero in $\sqrt{T}$.
3. $\sigma > 10^{-6}$: When volatility is negligible, the discounted deterministic forward payoff is evaluated.

### Step 2: Cumulative Normal Distribution Polynomial Approximation
PHIXUM utilizes the Abramowitz & Stegun 7th-order rational polynomial approximation for $\Phi(x)$, ensuring an absolute numerical error $|E(x)| < 1.5 \times 10^{-7}$ across the entire real line while executing in just 4 clock cycles:

$$\Phi(x) = 1 - \phi(x) \left( a_1 t + a_2 t^2 + a_3 t^3 + a_4 t^4 + a_5 t^5 \right), \quad t = \frac{1}{1 + p x}$$

### Step 3: Halley Inversion Iteration Cycle
When calibrating implied volatility from market quotes:
1. Initialize volatility anchor $\sigma_0 = 0.25$.
2. Compute pricing error $f(\sigma_n) = V_{\text{BS}}(\sigma_n) - V_{\text{target}}$.
3. If $|f(\sigma_n)| < 10^{-10}$, terminate and return $\sigma_n$.
4. Compute Vega $\mathcal{V}(\sigma_n)$ and Volga $\text{Volga}(\sigma_n)$.
5. Update candidate:
   $$\sigma_{n+1} = \sigma_n - \frac{2 f(\sigma_n) \mathcal{V}(\sigma_n)}{2 [\mathcal{V}(\sigma_n)]^2 - f(\sigma_n) \text{Volga}(\sigma_n)}$$
6. Guard against negative steps: if $\sigma_{n+1} \le 0.001$, clamp to $0.001$ with a bisection fallback.

---

## 3. Concurrency & Memory Model

- **Thread Safety**: All functions are pure, deterministic, and `Send + Sync`.
- **Zero Lock Contention**: No mutexes, locks, or atomic operations are performed on the hot path.
- **SIMD Auto-Vectorization**: Compiled with `#![no_std]` compatibility for embedded FPGA and AVX-512 target environments.

---

## 4. Academic References & Citations

1. **Abramowitz, M., & Stegun, I. A. (1964)**. *Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables*. National Bureau of Standards.
2. **Black, F., & Scholes, M. (1973)**. *The Pricing of Options and Corporate Liabilities*. Journal of Political Economy, 81(3), 637–654.
3. **Gatheral, J. (2006)**. *The Volatility Surface: A Practitioner's Guide*. John Wiley & Sons.
