# SPEC-005: Program Synthesis for Execution & Strategy DSL

## 1. Executive Summary & Theoretical Grounding

> **Deep Learning Concept Reference (Chollet DL Book §14.5A)**:
> *"The author's long-term vision is that models will become more like programs than fixed chains of differentiable layers. A major mechanism for this is program synthesis: searching over possible programs to find one that satisfies a specification. Deep learning guides the search over discrete program structures, avoiding combinatorial explosion."*

Instead of handcrafting static execution logic, Phixum defines an algorithmic **Strategy DSL**. A neural heuristic search engine explores candidate execution programs (e.g. Adaptive TWAP, Iceberg Slicers, Cross-Venue Gamma Neutralizers), synthesizing provably safe, optimal execution code on-the-fly.

---

## 2. Architectural Hierarchy Tree

```
phixum-strategy / phixum-trading
├── Strategy Domain-Specific Language (DSL)
│   ├── Expression AST Nodes: Expr (Prices, Spreads, Positions, Volatilities, Arithmetic)
│   ├── Condition AST Nodes: Condition (Comparators, Logic AND/OR/NOT, Thresholds)
│   ├── Action AST Nodes: Action (SubmitLimit, CancelOrder, HedgeDelta, Slicing)
│   └── Program Structure: StrategyProgram (Guards, ExecutionBlock, TerminationCondition)
├── Neural-Guided Program Synthesizer
│   ├── Monte Carlo Tree Search (MCTS) AST Synthesizer
│   ├── Genetic Mutation & Crossover Operators
│   │   ├── Subtree Replacement Mutation
│   │   ├── Parameter Gaussian Jittering
│   │   └── Invariant-Preserving Macro Crossover
│   └── Neural Heuristic Branch Pruner: Evaluates candidate ASTs against performance manifolds
├── Formal Safety Type-Checker
│   ├── Bounded Execution Proof: Proves program terminates in finite steps (no infinite loops)
│   ├── Margin Invariant Checker: Proves maximum capital commitment ≤ CollateralLimit
│   ├── Delta Bound Checker: Proves aggregate synthesized orders do not exceed max inventory
│   └── Re-Entrancy & Concurrency Guard: Asserts atomic state transitions
└── Bytecode Compilation & JIT Execution Engine
    ├── Compact Bytecode Representation (Zero-Allocation Bytecode Opcodes)
    ├── Stack-Based Virtual Machine (VM)
    └── Hot-Reload Strategy Engine (Live Code Swapping Without Restart)
```

---

## 3. Component Interaction & Execution Flow

```mermaid
flowchart TD
    A[Execution Goal: Large Option Position / Vol Arb] --> B[Neural Heuristic Search Engine]
    
    subgraph "Program Synthesis Loop"
        B --> C[Candidate AST Generator: Grammar Primitives]
        C --> D[Neural Heuristic Pruner: Score AST Potential]
        D -- Score < Threshold --> E[Prune Subtree: Avoid Combinatorial Explosion]
        D -- Promising Candidate --> F[Formal Safety Type-Checker]
        
        F -- Fails Termination / Margin Proof --> G[Reject & Mutate]
        G --> C
        
        F -- Passes Formal Proof --> H[Virtual Machine Sandbox Backtest]
        H --> I[Evaluate Execution Slippage & Risk]
        I --> J{Optimal Strategy Found?}
        J -- No --> G
        J -- Yes --> K[Compile to Bytecode]
    end
    
    K --> L[Hot-Reload into Live Execution Engine]
    L --> M[Execute Synthesized Micro-Orders on Exchange]
    
    subgraph "Safety Typecheck Proofs"
        F --> F1[Proof 1: Bounded Execution Steps ≤ MaxSteps]
        F --> F2[Proof 2: Total Margin ≤ CollateralToken]
        F --> F3[Proof 3: Non-Reentrant Action Chains]
    end
```

---

## 4. Technical Specification & Data Structures

### 4.1 Strategy DSL Grammar Specification

| AST Node Category | Variant Name | Parameters | Formal Semantic | Safety Invariant Checked |
| :--- | :--- | :--- | :--- | :--- |
| **`Expr`** | `MarketMid` | `InstrumentId` | Returns current book mid-price | Non-zero price assertion |
| **`Expr`** | `VolSkew` | `InstrumentId` | Returns instantaneous 25d risk-reversal skew | Bounded $[-1.0, +1.0]$ |
| **`Expr`** | `NetDelta` | `Asset` | Returns aggregate portfolio delta | Real-time position query |
| **`Expr`** | `BinOp` | `Op, Box<Expr>, Box<Expr>` | Evaluates arithmetic $+,-,\times,\div$ | Division-by-zero protection |
| **`Condition`** | `Compare` | `CompOp, Expr, Expr` | Evaluates $<, \le, >, \ge, ==$ | Deterministic boolean output |
| **`Condition`** | `TimeElapsed` | `u64 (nanos)` | Returns true if duration has passed | Monotonic clock guarantee |
| **`Action`** | `SubmitLimit` | `Side, Expr (price), Expr (qty)` | Emits limit order to matching core | Collateral single-spend check |
| **`Action`** | `SliceTWAP` | `TotalQty, Intervals, Duration` | Spawns time-weighted child slices | Bounded slice count $\le 100$ |
| **`Action`** | `HedgeDelta` | `TargetDelta, MaxSlippage` | Dispatches minimum-cost delta hedge | Minimum fill size check |

---

## 5. Rust Implementation Signatures

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    MarketMid(InstrumentId),
    VolSkew(InstrumentId),
    NetDelta(String),
    Constant(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    SubmitLimit { instrument: InstrumentId, side: OrderSide, price: Expr, qty: Expr },
    Cancel(uuid::Uuid),
    SliceTWAP { total_qty: f64, num_slices: usize, interval_ns: u64 },
    HedgeDelta { target: Expr },
    Sequence(Vec<Action>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyProgram {
    pub name: String,
    pub guards: Vec<Expr>,
    pub body: Action,
    pub max_execution_time_ns: u64,
}

pub struct StrategySynthesizer {
    heuristic_model: Arc<NeuralSearchHeuristic>,
    max_depth: usize,
}

impl StrategySynthesizer {
    pub fn new(heuristic_model: Arc<NeuralSearchHeuristic>, max_depth: usize) -> Self;

    pub fn synthesize_program(
        &self,
        goal: &ExecutionGoal,
        market_profile: &MarketProfile,
    ) -> Result<StrategyProgram, SynthesisError>;

    pub fn verify_safety(&self, program: &StrategyProgram) -> Result<(), SafetyTypeError>;
}

pub struct StrategyVirtualMachine {
    stack: Vec<f64>,
    max_cycles: usize,
}

impl StrategyVirtualMachine {
    pub fn new(max_cycles: usize) -> Self;
    pub fn execute(&mut self, program: &StrategyProgram, env: &MarketEnv) -> Result<ExecutionTrace, VmError>;
}
```

---

## 6. Verification & Test Criteria

1. **Halting & Bounded Execution Proof**: The static typechecker must reject any synthesized AST containing unmetered recursion or indefinite while loops without progress guarantees.
2. **Search Efficiency & Pruning**: In synthesizing an adaptive TWAP execution algorithm for 100 BTC options, the neural heuristic pruner must eliminate $>95\%$ of search permutations within $50\text{ms}$.
3. **Execution Correctness in Paper Sandbox**: Running the synthesized bytecode inside `SandboxExecutionClient` must match the analytical target execution curve within $1.5\text{bps}$ total slippage.
4. **VM Cycle Bound Protection**: The stack virtual machine must terminate with `VmError::MaxCyclesExceeded` if execution exceeds $10,000$ operations without reaching a terminal action.
