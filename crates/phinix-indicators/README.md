# `phixum-indicators` — Real-Time Streaming Technical & Volatility Estimators

`phixum-indicators` implements sub-microsecond, stateful technical analysis and volatility estimation algorithms tailored for high-frequency crypto options quoting and dynamic delta hedging.

---

## 1. Architectural Mission & Quantitative Foundations

Accurate volatility estimation is the single most critical parameter in Black-Scholes options pricing. A market maker relying solely on lagged historical close volatility will misprice options during intraday volatility expansions, resulting in adverse selection and toxic order flow execution.

```
       +-------------------------------------------------------+
       |             Streaming Trade & Bar Ingress             |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                        |                        |
         ▼                        ▼                        ▼
  +--------------+         +--------------+         +--------------+
  | ParkinsonVol |         | GarmanKlass  |         | RealizedVol  |
  | High-Low Log |         | OHLC Returns |         | Log-Returns  |
  | 5x Efficiency|         | 8x Efficiency|         | N-Period Var |
  +--------------+         +--------------+         +--------------+
         │                        │                        │
         +------------------------+------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |             Black-Scholes Skew Calibration            |
       |  • Dynamic Spread Widening under Vol Spikes           |
       |  • Delta-Hedging Band Scaling                         |
       +-------------------------------------------------------+
```

---

## 2. Mathematical Formulations

### A. Parkinson High-Low Volatility
Parkinson's volatility estimator leverages the intraday high ($H_i$) and low ($L_i$) prices, providing approximately **5 times greater statistical efficiency** than standard close-to-close estimators:

$$\sigma_{\text{Parkinson}} = \sqrt{\frac{1}{4 \ln 2 \cdot N} \sum_{i=1}^N \left(\ln \frac{H_i}{L_i}\right)^2} \cdot \sqrt{\text{AnnualizationFactor}}$$

### B. Garman-Klass Multi-Point Volatility
Garman-Klass incorporates open ($O_i$), high ($H_i$), low ($L_i$), and close ($C_i$) data, achieving **up to 8 times greater statistical efficiency** by accounting for trend and intra-period jump dynamics:

$$\sigma_{\text{GK}} = \sqrt{\frac{1}{N} \sum_{i=1}^N \left[ 0.5 \left(\ln \frac{H_i}{L_i}\right)^2 - (2\ln 2 - 1) \left(\ln \frac{C_i}{O_i}\right)^2 \right]} \cdot \sqrt{\text{AnnualizationFactor}}$$

### C. Exponential Moving Average (EMA)
Stateful streaming exponential smoothing running in $O(1)$ constant time:

$$\text{EMA}_t = \alpha \cdot P_t + (1 - \alpha) \cdot \text{EMA}_{t-1}, \quad \text{where } \alpha = \frac{2}{N + 1}$$

### D. Bollinger Bands & Volatility Envelopes
$$\text{Upper} = \text{SMA}_N(P) + k \cdot \sigma_N(P), \quad \text{Lower} = \text{SMA}_N(P) - k \cdot \sigma_N(P)$$
$$\text{Bandwidth} = \frac{\text{Upper} - \text{Lower}}{\text{Middle}}$$

---

## 3. Rust API Reference & Code Usage

```rust
use phixum_indicators::{ExponentialMovingAverage, GarmanKlassVolatility, BollingerBands};

// 1. Initialize EMA with 20-period smoothing
let mut ema = ExponentialMovingAverage::new(20);
let current_ema = ema.update(65_250.0);

// 2. Compute annualized Garman-Klass volatility from OHLC history
let gk = GarmanKlassVolatility::new(365.25); // Crypto 365-day annualization
let opens = [64900.0, 65100.0];
let highs = [65300.0, 65450.0];
let lows = [64850.0, 65000.0];
let closes = [65100.0, 65200.0];
if let Some(vol) = gk.compute(&opens, &highs, &lows, &closes) {
    println!("Garman-Klass Volatility: {:.2}%", vol * 100.0);
}
```

---

## 4. Module Organization

```
phixum-indicators
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs          # Indicator exports and integration tests
    ├── ema.rs          # Exponential Moving Average
    ├── sma.rs          # Simple Moving Average
    ├── volatility.rs   # Realized, Parkinson, and Garman-Klass volatility
    ├── bollinger.rs    # Bollinger Bands and bandwidth
    ├── rsi.rs          # Relative Strength Index
    └── atr.rs          # Average True Range
```
