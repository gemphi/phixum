# Geometric System Tree (`TREE.MD`)

The PHIXUM platform is structured as a **single, unified, non-cyclic tree** of logical value-pairs.

## 1. Directory & Compilation Tree
Every crate resides as a strict node in the workspace compilation DAG, rooted at the pure model layer:

```
                  ▲ [phixum-node] (Runtime Entry Node)
                  │
        ┌─────────┴─────────┐
        ▼                   ▼
 [phixum-strategy]   [phixum-execution]
   ├── phixum-pricing  ├── phixum-risk
   └── phixum-ml       └── phixum-persistence
        │                    │
        └─────────┬──────────┘
                  ▼
          [phixum-model] (Root Value Node)
```

## 2. Real-Time Actor Topology Shape
The execution flow is structured as a geometric, non-intersecting pipeline of stream transformations:

```
 ┌─────────────────┐       SPSC Channel       ┌─────────────────┐
 │   ws_data (0)   │ ═══════════════════════➔ │  quote_loop (1) │
 └────────┬────────┘       Capacity 4096      └────────┬────────┘
          │                                            │
          │ Inflight Tick                              │ Submit Quote
          ▼                                            ▼
 ┌─────────────────┐                         ┌─────────────────┐
 │  Regime Filter  │                         │   RiskGateway   │
 └─────────────────┘                         └────────┬────────┘
                                                       │
                                                       │ Linear Ownership Move
                                                       ▼
                                             ┌─────────────────┐
                                             │  OrderManager   │
                                             └─────────────────┘
```

## 3. Branch Mapping: `TREE->{LBRAN-01, RBRAN-01}`
The geometric tree resolves into two mirrored trunks that converge at the runtime supervisor. Each branch represents a value-pair adapter pipeline whose arrows are reusable React diagram primitives inside the docs site.

```
                  [TREE-ROOT :: phixum-model]
                               │
        ┌──────────────────────┴──────────────────────┐
        ▼                                             ▼
[LBRAN-01 :: pricing → strategy]          [RBRAN-01 :: risk → execution]
        │                                             │
        ├── ► ArcSwap Snapshot Flow                   ├── ► InfallibleMutex Enforcement
        │                                             │
        └── ► Rayon Delta Reducers                    └── ► gRPC Streaming Edge Fanout
                               │
                               ▼
                  [SYNTHESIS :: phixum-node]
```

### Arrow Reference Table
| Arrow ID | Source Node | Target Node | Concept Link | React Diagram Token |
|----------|-------------|-------------|--------------|---------------------|
| `→-L1`   | `phixum-pricing` | `phixum-strategy` | Moves priced surfaces into policy builders | `@tree/arrow/LBRAN-01-core` |
| `→-L2`   | `phixum-ml` | `phixum-strategy` | Injects learned signals into tactical adapters | `@tree/arrow/LBRAN-01-ml` |
| `→-R1`   | `phixum-risk` | `phixum-execution` | Applies collateral and throttle configuration | `@tree/arrow/RBRAN-01-core` |
| `→-R2`   | `phixum-persistence` | `phixum-execution` | Commits fills through three-phase durability | `@tree/arrow/RBRAN-01-log` |
| `⇄-SYNC` | `phixum-node` | `phixum-model` | Runtime supervision back-propagates invariants | `@tree/arrow/root-feedback` |

Each arrow token is imported into the Docusaurus React components for the TREE section, keeping the documentation diagrams synchronized with the source topology.
