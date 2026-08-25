# SPEC-003: Anti-Shortcut Objectives & ARC-Style Rule Induction

## 1. Context & Motivation (DL Book Section 14.3)
The "Shortcut Rule" states that optimizing a model on a narrow metric causes it to exploit superficial dataset artifacts rather than learning true causal mechanisms. In quantitative trading, maximizing backtest Sharpe ratio reliably leads to curve-fitting strategies that collapse out-of-sample.

## 2. Technical Architecture

### 2.1 Multi-Objective Generalization Score
Instead of single-metric optimization, strategies are evaluated across a vector objective:
$$\mathcal{F}(\text{strategy}) = \begin{pmatrix} \text{Sharpe}_{\text{OOS}} \\ \text{Entropy}(\text{returns}) \\ \text{Capacity}_{\text{USD}} \\ \text{AdaptabilityScore} \end{pmatrix}$$
Where:
- $\text{Entropy}(\text{returns})$ measures payoff distribution breadth (penalizing martingale/blow-up profiles).
- $\text{AdaptabilityScore}$ evaluates time-to-recovery when regime parameters shift.

### 2.2 Relational Rule Induction Engine
Inspired by the Abstraction and Reasoning Corpus (ARC), the system induces discrete relational rules from streaming tick data:
$$\text{Condition}(\text{OrderflowImbalance} > 2.5 \land \text{Gamma} > 0.05) \implies \text{Action}(\text{SkewSpread}(+3.5\text{bps}))$$
Rules are kept minimal using Minimum Description Length (MDL) regularization.

## 3. Implementation Interfaces

```rust
pub struct MultiObjectiveEvaluator;

impl MultiObjectiveEvaluator {
    pub fn evaluate_generalization(&self, backtest_runs: &[BacktestResult]) -> GeneralizationScore;
    pub fn compute_mdl_penalty(&self, rule_ast: &StrategyRuleAST) -> f64;
}
```
