# SPEC-002: Extreme Generalization & Out-of-Distribution (OOD) Shift Guards

## 1. Executive Summary & Theoretical Grounding

> **Deep Learning Concept Reference (Chollet DL Book §14.2)**:
> *"The central distinction is between local generalization (handling new examples that remain close to the training distribution) and extreme generalization (using abstractions and reasoning to handle unfamiliar situations with little or no new data). Deep nets interpolate among known variations, but struggle with unknown unknowns."*

In market making and risk management, neural predictors trained on stationary or low-volatility historical distributions frequently collapse during liquidity crunches, oracle exploits, or cascade liquidations. This specification formalizes the **Out-of-Distribution (OOD) Anomaly Detection Engine**, **Kuramoto Phase Synchrony Detector**, and **Deterministic Circuit Breakers**.

---

## 2. Architectural Hierarchy Tree

```
phixum-risk / phixum-ml / phixum-analysis
├── OOD Shift Detection Engine
│   ├── Streaming Feature Vectorizer: [Δln(S), DVOL, BidAskSpread, OrderbookSkew, TradeVelocity]
│   ├── Online Covariance & Centroid Tracker (Welford-Algorithm Matrix)
│   ├── Mahalanobis Distance Engine: D_M(x_t) = sqrt((x_t - μ)^T Σ^(-1) (x_t - μ))
│   └── Anomaly Regime Classifier (Nominal ──► Elevated ──► Critical ──► Dislocated)
├── Kuramoto Phase Synchronization Monitor
│   ├── Venue Oscillator Phase Extractor: θ_j(t) = 2π * (ts mod P_j) / P_j
│   ├── Global Order Parameter Calculation: R(t) = |(1/N) * sum(exp(i * θ_j))|
│   ├── Phase Coherence Velocity: dR/dt (Tracks rapid cascade onset)
│   └── Cross-Venue Cascade Alarm (R(t) > 0.90)
├── Merton Jump-Diffusion Filter
│   ├── Continuous Brownian Decomposition: dS_t / S_t = (μ - λk)dt + σ dW_t + J_t dq_t
│   ├── Discrete Poisson Jump Extractor (Log-Normal Jump Amplitudes)
│   └── Jump Intensity Gauge: λ_jump (jumps / minute)
└── Deterministic Emergency Protection Circuit
    ├── Dynamic Margin Haircut Scaler: α_margin = 1.0 + min(4.0, D_M - θ_OOD)
    ├── Quoting Boundary Expansion: Spread_bid = Spread * α, Spread_ask = Spread * α
    ├── Hard Risk Boundary Fallback: Automatic inventory reduction & order cancellation
    └── Anti-Hysteresis Cooldown Manager (100 consecutive valid ticks required for recovery)
```

---

## 3. Component Interaction & Execution Flow

```mermaid
flowchart TD
    A[Multi-Venue Tick Stream: Deribit, Binance, OKX, Hyperliquid] --> B[Feature Vectorizer: x_t]
    A --> C[Phase Oscillator Engine: θ_j_t]
    
    B --> D[Mahalanobis Outlier Engine: D_M_x_t]
    C --> E[Kuramoto Order Parameter: R_t]
    
    D --> F{OOD Anomaly Evaluation}
    E --> F
    
    F -- Nominal: D_M < 3.0 & R_t < 0.60 --> G[Standard Neural Quoting Engine]
    F -- Elevated: 3.0 ≤ D_M < 6.0 --> H[Dynamic Haircut Scaling: 2x-3x Margin]
    F -- Critical: D_M ≥ 6.0 or R_t ≥ 0.90 --> I[Emergency Hard Circuit Breaker]
    
    H --> J[Widen Quoting Spreads on Manifold]
    I --> K[Cancel All Active Resting Orders]
    I --> L[Execute Delta Neutral Spot/Futures Hedge]
    I --> M[Publish Critical OOD Telemetry Event]
    
    subgraph "Anti-Hysteresis Recovery"
        K --> N[Monitor Cooling Buffer: 100 Ticks]
        N -- D_M < 2.0 Sustained --> G
        N -- Dislocation Continues --> I
    end
```

---

## 4. Technical Specification & Data Structures

### 4.1 OOD Regimes & Detection Metrics

| Metric Symbol | Formula / Method | Nominal Range | Elevated Threshold | Critical Cascade Trigger | Action Taken | Recovery Policy |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **$D_M(\mathbf{x}_t)$** | $\sqrt{(\mathbf{x} - \mathbf{\mu})^T \mathbf{\Sigma}^{-1} (\mathbf{x} - \mathbf{\mu})}$ | $[0.0, 2.5)$ | $[2.5, 5.0)$ | $\ge 5.0$ | Scale margins $2\times - 5\times$, expand spreads | 100 consecutive ticks $<2.0$ |
| **$R(t)$** | $\left\|\frac{1}{N}\sum_{j=1}^N e^{i\theta_j}\right\|$ | $[0.20, 0.60]$ | $[0.60, 0.85]$ | $\ge 0.90$ | Instant freeze of quoting, cancel resting liquidity | Phase dispersion $R(t) < 0.50$ |
| **$\lambda_{\text{jump}}$** | Poisson jump intensity ($\text{jumps}/\text{min}$) | $[0.0, 0.5]$ | $[0.5, 2.0]$ | $\ge 2.0$ | Disallow market orders, execute limit delta hedges | $\lambda < 0.2$ over 5 minutes |
| **$\Delta \text{DVOL}$** | $\text{DVOL}_t - \text{EMA}_{100}(\text{DVOL})$ | $(-2.0, +2.0)$ | $[+2.0, +6.0)$ | $\ge +6.0$ | Max inventory reduced to $25\%$ of limit | Normalization to $\pm 1.0$ |

### 4.2 Mathematical Formulations

#### 4.2.1 Streaming Welford Covariance Matrix
For streaming feature vector $\mathbf{x}_k \in \mathbb{R}^d$ at step $k$:
$$\mathbf{\mu}_k = \mathbf{\mu}_{k-1} + \frac{\mathbf{x}_k - \mathbf{\mu}_{k-1}}{k}$$
$$\mathbf{M}_k = \mathbf{M}_{k-1} + (\mathbf{x}_k - \mathbf{\mu}_{k-1})(\mathbf{x}_k - \mathbf{\mu}_k)^T$$
$$\mathbf{\Sigma}_k = \frac{\mathbf{M}_k}{k - 1}$$

#### 4.2.2 Kuramoto Order Parameter Dynamics
The global coherence $R(t) \in [0, 1]$ represents the magnitude of the mean phase vector:
$$R(t) e^{i \psi(t)} = \frac{1}{N} \sum_{j=1}^N e^{i \theta_j(t)}$$
When $R(t) \to 1$, individual venue price formation synchronizes into a monolithic liquidity drain.

---

## 5. Rust Implementation Signatures

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketRegime {
    LowVol,
    MedVol,
    HighVol,
    Dislocated { score: ordered_float::OrderedFloat<f64> },
    ExtremeTail,
}

#[derive(Debug, Clone)]
pub struct OodShiftGuard {
    dimension: usize,
    mean: Vec<f64>,
    covariance_inv: Vec<Vec<f64>>,
    threshold_elevated: f64,
    threshold_critical: f64,
    sample_count: u64,
}

impl OodShiftGuard {
    pub fn new(dimension: usize, threshold_elevated: f64, threshold_critical: f64) -> Self;
    pub fn update_and_score(&mut self, features: &[f64]) -> f64;
    pub fn compute_haircut_multiplier(&self, score: f64) -> f64;
    pub fn is_critical(&self, score: f64) -> bool;
}

pub struct KuramotoPhaseMonitor {
    venue_phases: Vec<f64>,
    threshold_cascade: f64,
}

impl KuramotoPhaseMonitor {
    pub fn new(num_venues: usize, threshold_cascade: f64) -> Self;
    pub fn update_phase(&mut self, venue_idx: usize, phase: f64);
    pub fn compute_order_parameter(&self) -> f64;
    pub fn is_cascade_detected(&self) -> bool;
}
```

---

## 6. Verification & Test Criteria

1. **Synthetic Flash Crash Replay**: Injecting a synthetic $20\sigma$ price and implied volatility dislocation must trigger $D_M \ge 6.0$ within $<100\mu\text{s}$, transitioning quoting to `ExtremeTail` mode.
2. **Phase Cascade Sensitivity**: Inducing synchronous phase alignment across 4 simulated venues must drive $R(t) > 0.90$, asserting order cancellation before venue latency queueing.
3. **Recovery & Anti-Hysteresis**: Transition back to `Nominal` state requires sustained $D_M < 2.0$ for a minimum cooling period of 100 consecutive valid ticks.
4. **Zero Heap Allocation in Scoring Path**: The streaming Mahalanobis distance calculation must execute with static pre-allocated matrices without heap allocation.
