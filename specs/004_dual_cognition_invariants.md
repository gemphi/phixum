# SPEC-004: Dual-Cognition Architecture (Value Intuition + Discrete Move Linear Logic)

## 1. Context & Motivation (DL Book Section 14.4)
True intelligence requires two complementary modes of abstraction:
1. **Value-Centric Analogy**: Continuous geometric similarity, intuition, fuzzy prototypes (deep learning, embeddings).
2. **Program-Centric Analogy**: Exact discrete structural reasoning, formal invariants, reusable procedures (symbolic reasoning, linear type systems).

## 2. Technical Architecture

```
┌────────────────────────────────────────────────────────┐
│                   DualCognitionEngine                  │
│                                                        │
│   Value-Centric Intuition      Program-Centric Invariants│
│   (Continuous Pricing / DL)    (Move Linear Logic / AST)│
│  ┌───────────────────────┐    ┌──────────────────────┐ │
│  │ Differentiable IV     │    │ CollateralResource   │ │
│  │ Regime Embeddings     │───►│ Single-Spend Move    │ │
│  │ Continuous Greeks     │    │ Formal Invariant AST │ │
│  └───────────────────────┘    └──────────────────────┘ │
│              │                           │             │
│              ▼                           ▼             │
│     Suggested Quote / Hedge     Validated Order Intent │
└────────────────────────────────────────────────────────┘
```

### 2.1 Move Linear Resource Guarantees
- Implemented via `CollateralResource` (derived from Diem Move linear resource model in `gemphi/diem`).
- Guarantees at compile time and runtime that margin collateral cannot be duplicated or double-spent across async quoting tasks.

### 2.2 Formal Invariant Verification
Before any order action is dispatched:
$$\sum \Delta_{\text{open\_orders}} + \Delta_{\text{positions}} \le \text{MaxDelta}_{\text{BTC}}$$
If an invariant fails, the symbolic verifier rejects the action regardless of the neural model's confidence.

## 3. Implementation Interfaces

```rust
pub struct DualCognitionEngine {
    intuition: Arc<NeuralIntuitionModel>,
    verifier: SymbolicInvariantVerifier,
}

impl DualCognitionEngine {
    pub fn evaluate_and_verify(
        &self,
        market_state: &MarketState,
        collateral: CollateralResource,
    ) -> Result<ValidatedOrderIntent, InvariantRejection>;
}
```
