# SPEC-004: Dual-Cognition Architecture (Value Intuition + Discrete Move Linear Logic)

## 1. Executive Summary & Theoretical Grounding

> **Deep Learning Concept Reference (Chollet DL Book §14.4)**:
> *"Intelligence requires two complementary modes of abstraction: (1) Value-centric analogy, comparing things by continuous similarity for perception, intuition, and pattern recognition; and (2) Program-centric analogy, comparing exact discrete structures and relationships for reasoning, planning, and formal manipulation. Future AI must combine both."*

In high-frequency options trading, continuous deep learning models provide perceptual intuition (volatility manifold shape, regime classification, micro-pricing signals), while discrete formal logic enforces strict mathematical invariants (Diem Move linear resource constraints, collateral single-spend guarantees, delta-limit bounds). This specification details the **Dual-Cognition Execution Architecture**.

---

## 2. Architectural Hierarchy Tree

```
phixum-strategy / phixum-risk / phixum-execution
├── DualCognitionEngine
│   ├── Value-Centric Intuition Subsystem (Continuous Manifolds)
│   │   ├── Continuous Implied Volatility Surface: TensorVolSurface
│   │   ├── Deep Greeks Predictor: (S, K, T, σ) ──► TensorGreeks
│   │   ├── Regime Probability Classifier: [P(LowVol), P(MedVol), P(HighVol)]
│   │   └── Desired Order Intent Generator: OrderIntentAST
│   └── Program-Centric Symbolic Verification Subsystem (Discrete Invariants)
│       ├── Move-Style Linear Resource Allocator: CollateralResource
│       │   ├── Single-Spend Guarantee: consume(self) ──► f64
│       │   ├── Safe Partitioning: split(self, amt) ──► (Collateral, Collateral)
│       │   └── Linear Aggregation: merge(self, other) ──► Collateral
│       ├── Pre-Trade Delta Invariant Checker: sum(Δ_open) + Δ_pos ≤ MaxDelta
│       ├── Pre-Trade Notional Invariant Checker: Notional_order ≤ MaxNotional
│       └── Post-Execution Collateral Release: release_collateral(order, resource)
└── Execution Arbiter & Event Bus Dispatcher
    ├── Confirmed Intent Validator: Result<ValidatedIntent, InvariantViolation>
    └── Infallible Order Dispatch: InfallibleMutex / EventBus
```

---

## 3. Component Interaction & Execution Flow

```mermaid
flowchart TD
    A[Market Ticks & Vol Surface State] --> B[Value-Centric Neural Intuition Engine]
    
    B --> C[Compute Continuous Price & Greeks]
    B --> D[Generate OrderIntentAST: Desired Bid/Ask/Hedge]
    
    D --> E[Dual-Cognition Arbiter]
    
    F[Collateral Vault: CollateralResource] --> G[Move Linear Type Splitter]
    G --> H[Allocated Collateral Linear Token]
    
    H --> E
    
    E --> I{Symbolic Invariant Verifier}
    
    subgraph "Discrete Move Invariant Checks"
        I --> I1{Delta Limit Check: Total Delta ≤ Limit}
        I --> I2{Collateral Exact Match: Value ≤ Token Value}
        I --> I3{Notional Limit Check: Notional ≤ MaxPerOrder}
    end
    
    I1 -- Invariant Holds --> J[Verified Valid Order]
    I2 -- Invariant Holds --> J
    I3 -- Invariant Holds --> J
    
    I1 -- Invariant Breached --> K[Reject Order & Log Audit Proof]
    I2 -- Invariant Breached --> K
    I3 -- Invariant Breached --> K
    
    K --> L[Return Collateral to Vault]
    J --> M[Dispatch to Matching Engine / Exchange Adapter]
```

---

## 4. Technical Specification & Data Structures

### 4.1 Dual-Cognition Subsystem Division

| Feature / Property | Value-Centric Intuition Engine | Program-Centric Symbolic Verifier |
| :--- | :--- | :--- |
| **Mathematical Domain** | Continuous Euclidean/Manifold ($\mathbb{R}^d$) | Discrete Symbolic AST & Linear Logic |
| **Primary Mechanism** | Differentiable Tensor Surfaces, Neural Skew | Move Linear Types, Invariant Predicates |
| **Primary Strength** | Fast pattern recognition, non-linear interpolation | Absolute safety, formal correctness guarantees |
| **Vulnerability Handled** | Black swans, hallucinations, OOD outliers | Complexity explosion, continuous noise |
| **Core Rust Types** | `TensorVolSurface`, `TensorGreeks`, `MarketRegime` | `CollateralResource`, `RiskLimits`, `OrderIntentAST` |
| **Output Type** | `ProposedQuoteIntent` | `Result<ValidatedIntent, InvariantRejection>` |

### 4.2 Move Linear Resource Invariants

The `CollateralResource` satisfies the linear type axioms:
1. **Non-Duplication**: `CollateralResource` does not implement `Copy`. It can only be moved or consumed.
2. **Conservation of Margin**: For any split operation $\text{split}(C_0, a) \to (C_1, C_2)$:
   $$\text{value}(C_1) + \text{value}(C_2) \equiv \text{value}(C_0)$$
3. **Deterministic Consumption**: The only method that extracts the numeric scalar is `.consume(self)`, which destroys the token and prevents double-allocation across asynchronous execution threads.

---

## 5. Rust Implementation Signatures

```rust
#[non_exhaustive]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollateralResource {
    pub amount_usd: f64,
}

impl CollateralResource {
    pub fn new(amount_usd: f64) -> Result<Self, CollateralError>;
    pub fn consume(self) -> f64;
    pub fn split(self, split_amount: f64) -> Result<(Self, Self), CollateralError>;
    pub fn merge(self, other: Self) -> Self;
}

pub struct DualCognitionEngine {
    intuition_model: Arc<TensorVolSurface>,
    risk_gateway: Arc<RiskGateway>,
}

impl DualCognitionEngine {
    pub fn new(intuition_model: Arc<TensorVolSurface>, risk_gateway: Arc<RiskGateway>) -> Self;

    pub fn evaluate_and_verify(
        &self,
        market_state: &MarketState,
        allocated_collateral: CollateralResource,
    ) -> Result<ValidatedOrderIntent, InvariantRejection>;

    pub fn release_collateral_on_fill(
        &self,
        fill: &FillEvent,
        collateral: CollateralResource,
    );
}
```

---

## 6. Verification & Test Criteria

1. **Double-Spend Prevention Test**: Attempting to reuse a `CollateralResource` after passing it to an order validation method must produce a compile-time use-of-moved-value error or runtime linear token exhaustion.
2. **Invariant Priority Assertion**: When the neural intuition engine emits a $99.9\%$ confidence quoting signal that exceeds maximum net delta by $0.001\text{ BTC}$, the symbolic verifier must reject the order deterministically.
3. **Conservation of Margin Property Test**: Randomly generating 10,000 split and merge operations across 50 concurrent worker threads must conserve total allocated collateral with $0.00000000\text{ USD}$ variance.
