# SPEC-002: Extreme Generalization & Out-of-Distribution (OOD) Shift Guards

## 1. Context & Motivation (DL Book Section 14.2)
Neural models naturally excel at local interpolation within their training distribution, but catastrophically fail under extreme distribution shifts (the "unknown unknowns"). In options market making, sudden regime breaks (e.g. liquidity dry-ups, depegs, flash crashes) violate standard continuous diffusion assumptions.

## 2. Technical Architecture

### 2.1 Mahalanobis Outlier Detection
We maintain an online streaming covariance matrix $\mathbf{\Sigma}_t$ and running mean vector $\mathbf{\mu}_t$ of market features:
$$\mathbf{x}_t = [\Delta \ln S_t, \text{DVOL}_t, \text{Spread}_t, \text{Skew}_t, \text{TradeVelocity}_t]^T$$
The OOD anomaly distance $D_M(\mathbf{x}_t)$ is computed in real-time ($<50\text{ns}$):
$$D_M(\mathbf{x}_t) = \sqrt{(\mathbf{x}_t - \mathbf{\mu}_t)^T \mathbf{\Sigma}_t^{-1} (\mathbf{x}_t - \mathbf{\mu}_t)}$$

### 2.2 Kuramoto Phase Order Parameter $R(t)$
Coupling $N$ cross-venue oscillator phases $\theta_j(t)$ (derived from phasor frequency in `phiano`), the global synchronization metric is:
$$R(t) = \left| \frac{1}{N} \sum_{j=1}^N e^{i \theta_j(t)} \right|$$
- **Normal Flow**: $R(t) \in [0.2, 0.6]$ (healthy dispersed order flow across venues).
- **Cascade Anomaly**: $R(t) > 0.92$ (hyper-synchronized liquidation cascade across all venues).

### 2.3 Dynamic Circuit Breakers & Margin Scaling
When $D_M(\mathbf{x}_t) > \theta_{\text{OOD}}$ or $R(t) > 0.90$:
1. Dynamic margin haircuts scale by $\alpha = 1.0 + \min(4.0, (D_M - \theta_{\text{OOD}}))$.
2. Quoting spreads automatically widen to absorptive outer boundaries.
3. Inventory position limits tighten by $50\%$.

## 3. Implementation Interfaces

```rust
pub struct OodShiftGuard {
    covariance: [[f64; 5]; 5],
    mean: [f64; 5],
    threshold: f64,
}

impl OodShiftGuard {
    pub fn update(&mut self, obs: &[f64; 5]) -> OodState;
    pub fn margin_multiplier(&self, score: f64) -> f64;
}
```
