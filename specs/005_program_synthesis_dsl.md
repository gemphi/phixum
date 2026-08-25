# SPEC-005: Program Synthesis for Execution & Strategy DSL

## 1. Context & Motivation (DL Book Section 14.5A)
Future AI models are programs rather than static chains of differentiable layers. Instead of handcrafting every slicing or quoting algorithm, we define a domain-specific language (DSL) and use neural heuristics to guide program synthesis search over execution strategies.

## 2. Technical Architecture

### 2.1 Phixum Strategy DSL Grammar
```rust
pub enum Expr {
    MarketPrice(InstrumentId),
    Spread(InstrumentId),
    CurrentPosition(InstrumentId),
    RegimeScore,
    Const(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

pub enum Action {
    SubmitLimit { side: OrderSide, price: Expr, qty: Expr },
    Cancel(Uuid),
    HedgeDelta { target: Expr },
    Sequence(Vec<Action>),
}
```

### 2.2 Neural-Guided Synthesis Search
- Uses Monte Carlo Tree Search (MCTS) combined with genetic mutations over candidate ASTs.
- Neural valuation models evaluate intermediate AST nodes to prune unviable execution branches, avoiding combinatorial explosion.
- Safety Typechecker statically proves that synthesized ASTs always terminate and obey margin boundaries.

## 3. Implementation Interfaces

```rust
pub struct StrategySynthesizer {
    heuristic_evaluator: Arc<NeuralSearchHeuristic>,
    grammar: DslGrammar,
}

impl StrategySynthesizer {
    pub fn synthesize_execution_routine(
        &self,
        objective: &ExecutionGoal,
        market_profile: &MarketProfile,
    ) -> Result<SynthesizedProgram, SynthesisError>;
}
```
