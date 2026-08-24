# phixum

[![CI](https://github.com/phixum/phixum/workflows/CI/badge.svg)](https://github.com/phixum/phixum/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**phixum** is a production-grade, Rust-native options trading engine targeting Keyrock's three open engineering roles: Technical Lead (Rust), Engineering Lead: Options, and Head of Engineering: Options.

It demonstrates mastery of every technical requirement across all three roles in a single, cohesive codebase — a systematic options market-making platform for crypto derivatives.

## Features

- **Real-time Black-Scholes Pricing**: f32 hot-path for Greeks computation, f64 exact for risk aggregation
- **Implied Volatility Solver**: Halley iteration with full convergence fallback
- **Multi-Exchange Adapter**: Deribit adapter with trait-based extensibility for Bybit, OKX
- **Lock-Free Architecture**: `ArcSwap` snapshots, SPSC channels, zero-lock reads on hot path
- **Risk Gateway**: Position limits, margin checks, non-copyable CollateralResource
- **ML Integration**: RegimeClassifier, SpreadOptimiser, ModelRegistry, ShadowMode
- **Full DevOps**: Terraform (EKS/RDS/ECR), Helm charts, GitHub Actions CI/CD

## Quick Start

```bash
# Clone the repository
git clone https://github.com/phixum/phixum.git
cd phixum

# Build all crates
cargo build --release

# Run tests
cargo test --workspace

# Run the trading node
cargo run --release --bin phixum-node
```

## Architecture

```
phixum-node
  ├── phixum-strategy     # QuoteEngine, OptionChainManager, Block-STM Greeks
  │     ├── phixum-pricing      # Black-Scholes, IV solver
  │     ├── phixum-model        # Core domain types
  │     ├── phixum-risk         # RiskGateway, CollateralResource
  │     └── phixum-ml           # SpreadOptimiser, RegimeClassifier
  ├── phixum-execution    # OrderManager, InMemoryMatchingEngine
  ├── phixum-deribit      # Deribit exchange adapter
  ├── phixum-persistence  # PostgreSQL, HotStuff commit
  ├── phixum-grpc         # tonic gRPC server
  └── phixum-research     # Backtest CLI, model training
```

See [ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed design documentation.

## Project Structure

```
phixum/
├── crates/              # Rust workspace crates
│   ├── phixum-model/   # Domain types (no internal deps)
│   ├── phixum-pricing/ # Black-Scholes engine
│   ├── phixum-network/ # InfallibleMutex, ExchangeAdapter trait
│   ├── phixum-risk/    # Risk gateway, position limits
│   ├── phixum-execution/    # Order manager, matching engine
│   ├── phixum-deribit/      # Deribit HTTP + WebSocket
│   ├── phixum-strategy/     # Quote engine, chain manager
│   ├── phixum-persistence/  # PostgreSQL persistence
│   ├── phixum-grpc/         # gRPC API server
│   ├── phixum-ml/           # Machine learning components
│   ├── phixum-research/     # CLI for backtesting
│   └── phixum-node/         # Binary entry point
├── infra/               # Infrastructure as Code
│   ├── terraform/       # AWS EKS, RDS, ECR, IAM
│   └── k8s/            # Kubernetes manifests
├── helm/               # Helm charts for K8s deployment
├── docs/               # Architecture documentation
└── .github/workflows/  # CI/CD pipelines
```

## Technology Stack

| Layer | Technologies |
|-------|--------------|
| **Language** | Rust 1.82+ (async/await, tokio) |
| **Math** | libm, implied-vol, ordered-float |
| **Concurrency** | crossbeam, rayon, arc-swap |
| **Database** | PostgreSQL 16, sqlx |
| **Message Bus** | tokio broadcast, crossbeam SPSC |
| **Networking** | tokio-tungstenite (WS), reqwest (HTTP) |
| **Observability** | tracing, prometheus |
| **Infrastructure** | Terraform, AWS (EKS, RDS, ECR), Helm |
| **CI/CD** | GitHub Actions |

## Design Principles

1. **Lock-Free Reads**: All hot-path reads use `ArcSwap` snapshots — no mutex acquisition on quote path
2. **Type-Safe Resources**: `CollateralResource` cannot be copied (Move-VM pattern) — prevents double-spend
3. **f32 Hot Path**: Greeks compute in f32 (~4x faster), f64 for risk aggregation
4. **Zero-Allocation Events**: SPSC channels, pre-allocated buffers for market data
5. **Team Ownership Boundaries**: Each crate = one team, clear interface contracts

## Performance Targets

| Metric | Target |
|--------|--------|
| Quote latency | < 1ms (P99) |
| Greeks computation | < 10ms for 500 positions |
| Memory per connection | < 10 MB |
| Throughput | 10k quotes/sec |

## Development

```bash
# Run formatting check
cargo fmt --check

# Run linter
cargo clippy -- -D warnings

# Run tests with coverage
cargo tarpaulin --workspace

# Build Docker image
docker build -t phixum:latest .
```

## Deployment

```bash
# Deploy to staging
cd infra/terraform
terraform init
terraform apply -var-file=environments/staging.tfvars

# Deploy with Helm
helm upgrade --install phixum ./helm/phixum \
  --set image.tag=latest \
  --namespace default
```

## Documentation

- [Architecture Overview](docs/ARCHITECTURE.md) — Crate graph, data flow, design decisions
- [API Documentation](https://docs.rs/phixum) — Generated from doc comments
- [Infrastructure Guide](infra/README.md) — Terraform, K8s, AWS setup
- [Contributing](CONTRIBUTING.md) — Development guidelines

## References

- **Facebook/Diem**: Block-STM parallel executor, diem-infallible mutexes, HotStuff consensus
- **NautilusTrader v0.58**: Greeks types, Black-Scholes engine, option chain structures

## License

MIT License — See [LICENSE](LICENSE) for details.

---

Built with ❤️ in Rust for production-grade options market-making.
