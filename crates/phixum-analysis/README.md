# `phixum-analysis` — Quantitative Performance Attribution & Tail-Risk Analytics

`phixum-analysis` provides rigorous financial performance metrics, peak-to-trough drawdown engines, and heavy-tailed Value-at-Risk (VaR) / Expected Shortfall (CVaR) models for options and derivatives market making.

---

## 1. Architectural Mission & Quantitative Rigor

Market making strategies can appear profitable during calm regimes while harboring severe hidden tail risk (negative skewness and kurtosis). `phixum-analysis` implements standard risk metrics to quantify asymmetric downside risk, maximum capital degradation, and risk-adjusted excess returns.

```
       +-------------------------------------------------------+
       |             Equity Curve & Return Time Series         |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                        |                        |
         ▼                        ▼                        ▼
  +--------------+         +--------------+         +--------------+
  | Sharpe/Sortino|        | Max Drawdown |         | VaR / CVaR   |
  | Downside Dev |         | High-Water   |         | 95% & 99%    |
  | Excess Return|         | Mark Tracker |         | Tail Loss    |
  +--------------+         +--------------+         +--------------+
         │                        │                        │
         +------------------------+------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |              Portfolio Risk Attribution               |
       |  • Capital Allocation Sizing                          |
       |  • Stop-Loss & Risk Gateway Limits                    |
       +-------------------------------------------------------+
```

---

## 2. Mathematical Formulations

### A. Annualized Sharpe Ratio
Measures return generated per unit of total risk (standard deviation):

$$\text{Sharpe} = \frac{\mathbb{E}[R - R_f]}{\sigma(R)} \cdot \sqrt{\text{PeriodsPerYear}}$$

### B. Sortino Ratio & Downside Deviation
Replaces total variance with downside semi-variance, penalizing only negative return deviations below the target minimum acceptable return ($T$):

$$\text{Sortino} = \frac{\mathbb{E}[R - R_f]}{\sigma_{\text{downside}}} \cdot \sqrt{\text{PeriodsPerYear}}, \quad \text{where } \sigma_{\text{downside}} = \sqrt{\frac{1}{N} \sum_{i=1}^N \min(0, R_i - T)^2}$$

### C. Peak-to-Trough Maximum Drawdown
Tracks the largest percentage drop from a historical high-water mark:

$$\text{Drawdown}_t = \frac{\max_{0 \le s \le t} E_s - E_t}{\max_{0 \le s \le t} E_s}, \quad \text{MaxDrawdown} = \max_{0 \le t \le T} \text{Drawdown}_t$$

### D. Historical Value-at-Risk (VaR) & Expected Shortfall (CVaR)
- **VaR ($\alpha$)**: The $(1 - \alpha)$-quantile loss threshold over the evaluation horizon:
  $$\text{VaR}_\alpha(L) = \inf \{ \ell \in \mathbb{R} : P(L > \ell) \le 1 - \alpha \}$$
- **Expected Shortfall ($\text{CVaR}_\alpha$)**: The conditional expectation of loss given that the loss exceeds VaR:
  $$\text{CVaR}_\alpha = \mathbb{E}[L \mid L \ge \text{VaR}_\alpha]$$

---

## 3. Rust API Reference & Code Usage

```rust
use phixum_analysis::{sharpe_ratio, sortino_ratio, calculate_max_drawdown, value_at_risk, expected_shortfall};

let returns = vec![0.01, -0.005, 0.015, -0.02, 0.008, 0.012];
let periods_per_year = 365.25 * 24.0; // Hourly crypto periods

let sharpe = sharpe_ratio(&returns, 0.0, periods_per_year);
let sortino = sortino_ratio(&returns, 0.0, 0.0, periods_per_year);

let equity_curve = vec![100_000.0, 105_000.0, 98_000.0, 110_000.0];
let mdd = calculate_max_drawdown(&equity_curve);

let var_99 = value_at_risk(&returns, 0.99);
let cvar_99 = expected_shortfall(&returns, 0.99);
```

---

## 4. Module Organization

```
phixum-analysis
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs          # Analytics exports and integration tests
    ├── ratios.rs       # Sharpe, Sortino, and Calmar ratios
    ├── drawdown.rs     # Drawdown and high-water mark trackers
    └── var.rs          # Historical VaR and Expected Shortfall
```
