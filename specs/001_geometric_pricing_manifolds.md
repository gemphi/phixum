# SPEC-001: Geometric Pricing Manifolds & Differentiable Greek Tensors

## 1. Context & Motivation (DL Book Section 14.1)
Deep learning frames learning as finding smooth geometric transformations between high-dimensional manifolds. In options pricing, rather than treating discrete strikes and expiries as independent entities, we represent the entire option volatility surface as a continuous, differentiable $2\text{D}$ manifold:
$$\mathcal{M}: (K, T) \mapsto \sigma(K, T) \in \mathbb{R}^+$$

## 2. Technical Architecture

### 2.1 Smooth Volatility Manifold
The surface is represented via a parameterized tensor spline with guaranteed $C^2$ continuity:
- **Strike Dimension**: Log-moneyness coordinate $m = \ln(K / S_t)$.
- **Time Dimension**: $\tau = \sqrt{T - t}$ (standardized diffusion time scale).

### 2.2 Arbitrage-Free Boundary Invariants
To prevent non-physical arbitrage surfaces, the geometric manifold must satisfy:
1. **Calendar Arbitrage Free**: Total implied variance $w(m, \tau) = \sigma^2(m, \tau) \tau$ is non-decreasing with respect to time to maturity:
   $$\frac{\partial w}{\partial \tau} \ge 0$$
2. **Butterfly Arbitrage Free**: The implied probability density function $g(K) = \frac{\partial^2 C}{\partial K^2} \ge 0$ across all strikes $K > 0$.

### 2.3 Forward-Mode Automatic Differentiation
First-, second-, and cross-order Greeks are computed analytically through automatic differentiation:
$$\text{Delta} = \frac{\partial V}{\partial S}, \quad \text{Gamma} = \frac{\partial^2 V}{\partial S^2}, \quad \text{Vega} = \frac{\partial V}{\partial \sigma}, \quad \text{Vanna} = \frac{\partial^2 V}{\partial S \partial \sigma}, \quad \text{Volga} = \frac{\partial^2 V}{\partial \sigma^2}, \quad \text{Charm} = \frac{\partial^2 V}{\partial S \partial T}$$

## 3. Implementation Interfaces

```rust
pub struct DifferentiableManifold {
    control_points: Vec<[f64; 3]>, // [m, tau, iv]
    tension: f64,
}

impl DifferentiableManifold {
    pub fn surface_at(&self, strike: f64, spot: f64, expiry_years: f64) -> f64;
    pub fn compute_tensor_greeks(&self, inputs: &OptionInputs) -> TensorGreeks;
    pub fn verify_arbitrage_free(&self) -> Result<(), ArbitrageViolation>;
}
```
