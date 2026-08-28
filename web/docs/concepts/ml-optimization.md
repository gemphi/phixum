---
id: ml-optimization
title: ML & Automatic Differentiation for Greeks
sidebar_position: 5
---

# ML & Automatic Differentiation for Greeks

Traditional numerical finite-difference approximations (bumping spot, vol, and rate) require multiple PDE or Black-Scholes solver passes and introduce numerical instability for deep out-of-the-money options. **Phixum** implements forward-mode and reverse-mode **Automatic Differentiation (Autodiff)** directly inside the Rust pricing kernel.

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'background': 'transparent', 'mainBkg': 'transparent', 'nodeBorder': '#38bdf8', 'clusterBkg': 'transparent', 'clusterBorder': '#475569', 'lineColor': '#818cf8', 'textColor': '#f8fafc', 'primaryTextColor': '#f8fafc', 'nodeTextColor': '#f8fafc', 'edgeLabelBackground': '#0f172a'}}}%%
graph LR
    Input[Option Inputs: S, K, T, r, sigma] --> ForwardGraph[Autodiff Computation Graph]
    ForwardGraph --> Price[Exact Theoretical Price]
    ForwardGraph --> FirstOrder[1st Order: Delta, Vega, Theta, Rho]
    ForwardGraph --> SecondOrder[2nd Order: Gamma, Vanna, Volga]
    ForwardGraph --> ThirdOrder[3rd Order: Color, Speed, Ultima]
```

---

## 1. Dual Numbers & Dual-Vector SIMD

Phixum uses dual number arithmetic (`Dual<f64>`) to compute exact mathematical derivatives concurrently with the price evaluation in a single computational pass:

```rust
use phixum_pricing::autodiff::Dual;

pub fn black_scholes_price_and_greeks(
    spot: f64,
    strike: f64,
    time_to_maturity: f64,
    rate: f64,
    volatility: f64,
) -> (f64, f64, f64, f64) {
    // Wrap spot in dual number with seed = 1.0 to compute Delta
    let s_dual = Dual::variable(spot);
    let price_dual = black_scholes_formula(s_dual, strike, time_to_maturity, rate, volatility);
    
    let price = price_dual.value();
    let delta = price_dual.derivative();
    
    (price, delta, /* vega */, /* gamma */)
}
```

---

## 2. Neural Volatility Surface Regularization

To ensure implied volatility surfaces remain strictly arbitrage-free under sparse market quotes:
- **Breeden-Litzenberger Non-Negativity**: Loss functions penalize negative state price densities ($\partial^2 C / \partial K^2 < 0$).
- **Calendar Arbitrage Constraints**: Total variance curves are monotonically increasing in maturity ($\partial w / \partial T \ge 0$).
- **Real-Time Calibration**: Micro-neural networks adjust SVI/SABR parameters in sub-10 milliseconds upon market trade prints.
