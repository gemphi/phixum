# SPEC-003: Anti-Shortcut Objectives & ARC-Style Rule Induction

## 1. Executive Summary & Theoretical Grounding

> **Deep Learning Concept Reference (Chollet DL Book §14.3)**:
> *"The Shortcut Rule: when a system is optimized for one narrow metric, it will exploit any available shortcut to improve that metric, often sacrificing qualities not measured—such as efficiency, maintainability, or adaptability. Progress toward general AI requires tests that reward adaptation to tasks neither the system nor its creators anticipated (e.g. the Abstraction and Reasoning Corpus - ARC)."*

In algorithmic trading, strategies optimized solely against historical backtest Sharpe ratios exploit dataset artifacts (e.g. regime-specific drift, low-volatility carry shortcuts), creating fragile systems. This specification details **Multi-Objective Generalization Metrics**, **Cross-Epoch Walk-Forward Matrices**, and **Relational Rule Induction Engine**.

---

## 2. Architectural Hierarchy Tree

```
phixum-analysis / phixum-ml / phixum-backtest
├── Multi-Objective Generalization Scoring Engine
│   ├── Out-of-Sample Sharpe Ratio (OOS Sharpe)
│   ├── Payoff Distribution Entropy: H(R) = -sum(p_i * ln(p_i))
│   ├── Capital Capacity Scaling Bound: C_max(slippage <= 5bps)
│   ├── Regime Invariance Penalty: Var_regimes(ProfitFactor)
│   └── Minimum Description Length (MDL) Complexity Regularizer: L_total = L_err + λ * |AST|
├── Non-Contiguous Walk-Forward Validation Matrix
│   ├── Epoch Partitioner (5 Disjoint Market Eras: Bull, Bear, Chop, Crisis, Structural Shift)
│   ├── Zero-Retraining Cross-Epoch Evaluator
│   └── Generalization Degradation Coefficient: G_deg = 1.0 - (Sharpe_OOS / Sharpe_IS)
└── ARC-Inspired Symbolic Rule Induction Engine
    ├── Relational Feature Extractor (Skew, Imbalance, Delta, Gamma, Microstructure)
    ├── Symbolic Primitive Combinator (Condition -> Action Rules)
    ├── Few-Shot Regime Adapter (N <= 50 observed trade adaptation)
    └── Rule Complexity Pruner (Occam's Razor Filter)
```

---

## 3. Component Interaction & Execution Flow

```mermaid
flowchart TD
    A[Candidate Strategy / Quoting Parameter Set] --> B[Non-Contiguous Epoch Slicer]
    
    subgraph "Walk-Forward Validation Matrix"
        B --> B1[Epoch 1: 2021 Bull Run]
        B --> B2[Epoch 2: 2022 Deleveraging]
        B --> B3[Epoch 3: 2023 Low-Vol Chop]
        B --> B4[Epoch 4: 2024 ETF Inflow]
        B --> B5[Epoch 5: Synthetic Black Swan]
    end
    
    B1 --> C[Multi-Objective Fitness Evaluator]
    B2 --> C
    B3 --> C
    B4 --> C
    B5 --> C
    
    C --> D[Compute Payoff Entropy: H_R]
    C --> E[Compute Regime Invariance: Var_regimes]
    C --> F[Compute MDL Complexity Penalty]
    
    D --> G{Composite Generalization Score}
    E --> G
    F --> G
    
    G -- High Overfitting Detected: G_deg > 0.40 --> H[Trigger ARC-Style Rule Induction]
    G -- Robust Generalization: G_deg <= 0.15 --> I[Approve Model for Production Shadow Mode]
    
    H --> J[Induce Relational Invariant Rules]
    J --> K[Adapt Quoting Policy within 50 Trades]
```

---

## 4. Technical Specification & Data Structures

### 4.1 Multi-Objective Generalization Metrics

| Metric Component | Mathematical Formulation | Target Threshold | Shortcut Guard Function |
| :--- | :--- | :--- | :--- |
| **OOS Sharpe** | $\frac{\mathbb{E}[R_{\text{OOS}}] - R_f}{\sigma(R_{\text{OOS}})}$ | $\ge 2.50$ | Baseline risk-adjusted return verification |
| **Payoff Entropy $H(R)$** | $-\sum_{b=1}^B p_b \ln p_b$ | $\ge 2.80\text{ nats}$ | Penalizes asymmetric martingale blowup shortcuts |
| **Regime Invariance $I_{\text{reg}}$** | $\frac{1}{\text{Var}_{k \in \text{Regimes}}(\text{Sharpe}_k) + 0.1}$ | $\ge 4.0$ | Ensures strategy does not depend on a single regime |
| **Capacity $C_{\text{max}}$** | $\max V \text{ s.t. } \text{Slippage}(V) \le 5\text{bps}$ | $\ge \$10\text{M}$ | Prevents illiquid micro-structure curve-fitting |
| **MDL Complexity Penalty** | $\lambda \cdot (\text{NodeCount}(\text{AST}) + 2 \cdot \text{ParamCount})$ | $\le 0.15$ | Enforces Occam's razor on strategy logic |

### 4.2 Mathematical Formulations

#### 4.2.1 Composite Generalization Fitness
$$\mathcal{S}_{\text{gen}} = \omega_1 \text{Sharpe}_{\text{OOS}} + \omega_2 H(R) + \omega_3 I_{\text{reg}} - \lambda_{\text{MDL}} |\text{AST}|$$
Where weights $\sum \omega_i = 1.0$ and $\lambda_{\text{MDL}} = 0.05$.

#### 4.2.2 Relational Rule Grammar
A strategy rule induced on-the-fly follows the formal grammar:
$$\text{Rule} := \text{IF } \mathcal{C}(\mathbf{x}_t) \text{ THEN } \mathcal{A}(\text{QuotePolicy})$$
$$\mathcal{C}(\mathbf{x}) := \text{CompOp}(\text{Feature}_a, \text{Feature}_b + k \cdot \sigma_b)$$
$$\mathcal{A} := \text{SetSpread}(\Delta_{\text{bps}}) \mid \text{SkewQuote}(\text{bias}) \mid \text{HedgeDelta}(\text{target})$$

---

## 5. Rust Implementation Signatures

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralizationScore {
    pub composite_score: f64,
    pub oos_sharpe: f64,
    pub payoff_entropy: f64,
    pub regime_invariance: f64,
    pub capacity_usd: f64,
    pub mdl_penalty: f64,
    pub degradation_coefficient: f64,
}

pub struct MultiObjectiveEvaluator {
    weights: [f64; 4],
    mdl_lambda: f64,
}

impl MultiObjectiveEvaluator {
    pub fn new(weights: [f64; 4], mdl_lambda: f64) -> Self;
    pub fn evaluate_runs(&self, backtest_runs: &[BacktestResult], ast_size: usize) -> GeneralizationScore;
    pub fn is_production_ready(&self, score: &GeneralizationScore) -> bool;
}

pub struct RuleInductionEngine {
    max_rules: usize,
    mdl_budget: usize,
}

impl RuleInductionEngine {
    pub fn new(max_rules: usize, mdl_budget: usize) -> Self;
    pub fn induce_rules_from_trades(&self, trades: &[FillEvent], ticks: &[MarketDataTick]) -> Vec<StrategyRuleAST>;
    pub fn adapt_few_shot(&self, current_policy: &mut StrategyParams, recent_trades: &[FillEvent]);
}
```

---

## 6. Verification & Test Criteria

1. **Anti-Shortcut Verification**: A synthetic strategy exploiting an in-sample martingale shortcut must score $H(R) < 1.0$, failing production approval despite $\text{Sharpe}_{\text{IS}} > 5.0$.
2. **Walk-Forward Invariance**: Across 5 non-contiguous market epochs, the degradation coefficient must satisfy $G_{\text{deg}} \le 0.25$.
3. **Few-Shot Adaptation Convergence**: The rule induction engine must adapt quoting spreads to an unannounced volatility doubling within $N \le 50$ observed trade fills.
