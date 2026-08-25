# SPEC-001: Geometric Pricing Manifolds & Differentiable Greek Tensors

## 1. Executive Summary & Theoretical Grounding

> **Deep Learning Concept Reference (Chollet DL Book §14.1)**:
> *"Deep learning is geometry: inputs and targets are converted into high-dimensional vectors, and a model learns a sequence of differentiable transformations that map one continuous geometric space to another. The standard workflow builds on vectorized representation, baseline establishment, capacity tuning, and rigorous validation."*

In quantitative options market making, discrete order books and quote grids are projections of an underlying continuous volatility manifold:
$$\mathcal{M}_{\text{vol}}: (K, T) \mapsto \sigma_{\text{implied}}(K, T) \in \mathbb{R}^+$$

This specification defines the continuous differentiable tensor surface, forward-mode automatic differentiation engine, and high-order Greek tensors ($Vanna, Volga, Charm, Speed, Color$) that replace ad-hoc discrete interpolation with smooth geometric manifold transformations.

---

## 2. Architectural Hierarchy Tree

```
phixum-pricing / phixum-model
├── Differentiable Volatility Manifold
│   ├── Coordinate Transformation: (K, S_t, T) ──► (ln(K/S_t), sqrt(T - t))
│   ├── 2D Tensor Spline Kernel: Gaussian radial basis / cubic B-spline
│   ├── Continuous Manifold Evaluator: vol_at(strike, expiry_years) ──► f64
│   └── Boundary Invariant Enforcer (Arbitrage-Free Conditions)
│       ├── Calendar Arbitrage Guard: ∂w/∂τ ≥ 0
│       └── Butterfly Arbitrage Guard: g(K) = ∂²C/∂K² ≥ 0
├── Forward-Mode Automatic Differentiation Engine
│   ├── Dual Number Algebra: x + εx' (ε² = 0)
│   ├── Transcendental Elementary Derivatives: ln, exp, sqrt, powf
│   ├── Normal Distribution Functions: erf, norm_cdf, norm_pdf
│   └── High-Order Forward Derivative Chaining: Dual2 { val, der1, der2 }
└── High-Order Greek Tensor Engine
    ├── First-Order Sensitivities
    │   ├── Delta: ∂V/∂S
    │   ├── Vega: ∂V/∂σ
    │   ├── Theta: -∂V/∂t
    │   └── Rho: ∂V/∂r
    ├── Second-Order & Cross-Sensitivities
    │   ├── Gamma: ∂²V/∂S²
    │   ├── Volga (Vomma): ∂²V/∂σ²
    │   ├── Vanna: ∂²V/∂S∂σ = ∂(Vega)/∂S
    │   └── Charm (Delta Decay): -∂²V/∂S∂t
    └── Third-Order Sensitivities
        ├── Speed: ∂³V/∂S³ = ∂(Gamma)/∂S
        └── Color (Gamma Decay): -∂³V/∂S²∂t
```

---

## 3. Component Interaction & Execution Flow

```mermaid
flowchart TD
    A[Market Ticks: S_t, Trades, Quotes] --> B[Log-Moneyness & Diffusion Scaler]
    B --> C[TensorVolSurface Manifold: M_vol]
    C --> D{Arbitrage Invariant Verification}
    D -- Violation Detected --> E[Manifold Projection & Regularization]
    D -- Verified Valid --> F[Dual Number Autodiff Evaluator]
    E --> F
    F --> G[TensorGreeks Vector Generation]
    G --> H[QuoteEngine & DeltaHedger Dispatch]
    
    subgraph "Differentiable Greek Pipeline"
        F --> F1[Delta: ∂V/∂S]
        F --> F2[Gamma: ∂²V/∂S²]
        F --> F3[Vega: ∂V/∂σ]
        F --> F4[Vanna: ∂²V/∂S∂σ]
        F --> F5[Volga: ∂²V/∂σ²]
        F --> F6[Charm: -∂²V/∂S∂t]
        F --> F7[Speed: ∂³V/∂S³]
        F --> F8[Color: -∂³V/∂S²∂t]
    end
```

---

## 4. Technical Specification & Data Structures

### 4.1 Greek Tensor & Manifold Data Structures

| Field | Type | Unit | Derivative Definition | Financial Impact & Hedging Usage |
| :--- | :--- | :--- | :--- | :--- |
| `delta` | `f64` | Shares / BTC | $\frac{\partial V}{\partial S}$ | Spot directional exposure (linear hedge) |
| `gamma` | `f64` | $\text{Shares} / \$$ | $\frac{\partial^2 V}{\partial S^2}$ | Curvature / re-hedging frequency trigger |
| `vega` | `f64` | $\$ / 1\%\text{ vol}$ | $\frac{\partial V}{\partial \sigma}$ | Volatility exposure (calendar/straddle hedge) |
| `theta` | `f64` | $\$ / \text{day}$ | $-\frac{\partial V}{\partial t}$ | Time decay cost / carrying yield |
| `rho` | `f64` | $\$ / 1\%\text{ rate}$ | $\frac{\partial V}{\partial r}$ | Cost of carry sensitivity / funding rate exposure |
| `vanna` | `f64` | $\Delta / 1\%\text{ vol}$ | $\frac{\partial^2 V}{\partial S \partial \sigma}$ | Delta decay per volatility shock (skew risk) |
| `volga` | `f64` | $\text{Vega} / 1\%\text{ vol}$ | $\frac{\partial^2 V}{\partial \sigma^2}$ | Convexity of volatility surface (wing sizing) |
| `charm` | `f64` | $\Delta / \text{day}$ | $-\frac{\partial^2 V}{\partial S \partial t}$ | Weekend/overnight delta bleed adjustment |
| `speed` | `f64` | $\Gamma / \$$ | $\frac{\partial^3 V}{\partial S^3}$ | Gamma instability under sudden jump dislocations |
| `color` | `f64` | $\Gamma / \text{day}$ | $-\frac{\partial^3 V}{\partial S^2 \partial t}$ | Gamma decay rate per unit elapsed time |

### 4.2 Mathematical Formulations

#### 4.2.1 Total Implied Variance & Metric Coordinates
Let $m = \ln(K / S_t)$ represent log-moneyness and $\tau = T - t$ represent annualized time to expiry. Total implied variance is:
$$w(m, \tau) = \sigma^2(m, \tau) \cdot \tau$$

#### 4.2.2 Dual Number Differentiation
For any analytic function $f: \mathbb{R} \to \mathbb{R}$, evaluation on a dual number yields exact first derivatives without finite difference error:
$$f(x + \epsilon x') = f(x) + \epsilon \cdot x' f'(x), \quad \epsilon^2 = 0$$

#### 4.2.3 Arbitrage Invariants
1. **Calendar Arbitrage**:
   $$\frac{\partial w(m, \tau)}{\partial \tau} \ge 0, \quad \forall m \in \mathbb{R}, \tau > 0$$
2. **Butterfly Arbitrage**:
   $$g(m) = \left(1 - \frac{m w'}{2w}\right)^2 - \frac{(w')^2}{4}\left(\frac{1}{w} + \frac{1}{4}\right) + \frac{w''}{2} \ge 0$$

---

## 5. Rust Implementation Signatures

```rust
pub struct Dual {
    pub val: f64,
    pub der: f64,
}

impl Dual {
    pub const fn constant(val: f64) -> Self { Self { val, der: 0.0 } }
    pub const fn variable(val: f64) -> Self { Self { val, der: 1.0 } }
    pub fn ln(self) -> Self;
    pub fn exp(self) -> Self;
    pub fn sqrt(self) -> Self;
    pub fn powf(self, n: f64) -> Self;
    pub fn norm_cdf(self) -> Self;
}

pub struct ManifoldPoint {
    pub strike: f64,
    pub expiry_years: f64,
    pub iv: f64,
}

pub struct TensorVolSurface {
    pub points: Vec<ManifoldPoint>,
    pub spot_reference: f64,
}

impl TensorVolSurface {
    pub fn new(spot_reference: f64) -> Self;
    pub fn add_point(&mut self, strike: f64, expiry_years: f64, iv: f64);
    pub fn vol_at(&self, strike: f64, expiry_years: f64) -> f64;
    pub fn compute_tensor_greeks(
        &self,
        spot: f64,
        strike: f64,
        expiry_years: f64,
        risk_free_rate: f64,
        is_call: bool,
    ) -> TensorGreeks;
    pub fn verify_arbitrage_free(&self, strikes: &[f64], expiries: &[f64]) -> Result<(), ArbitrageViolation>;
}
```

---

## 6. Verification & Test Criteria

1. **Analytical vs Autodiff Equivalence**: Automatic differentiation Greeks must match exact Black-Scholes analytical partial derivatives within machine precision ($\epsilon < 10^{-10}$).
2. **Smooth Manifold Continuity**: For any continuous trajectory $\gamma(t) = (K(t), T(t))$, $\lim_{\Delta t \to 0} \|\nabla \sigma(\gamma(t + \Delta t)) - \nabla \sigma(\gamma(t))\| = 0$.
3. **Arbitrage Invariant Enforcement**:
   - $\forall \tau_2 > \tau_1: w(m, \tau_2) \ge w(m, \tau_1)$.
   - $\forall K > 0: g(K) \ge 0$.
4. **SIMD Evaluation Throughput**: Evaluating 1,000 strikes across 10 expiry slices must execute in $<10\mu\text{s}$ on standard multi-core hardware.
