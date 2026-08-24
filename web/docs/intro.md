---
sidebar_position: 1
id: intro
title: Introduction
---

# Welcome to phixum

**phixum** is a production-grade, Rust-native options trading engine designed for systematic options market-making on crypto derivatives exchanges.

## What is phixum?

phixum combines high-performance computing with modern software engineering practices to deliver a trading platform that is:

- **Fast**: Lock-free reads, f32 hot-path for Greeks computation, parallel processing with Rayon
- **Safe**: Move-VM inspired resource management, comprehensive risk controls
- **Scalable**: Kubernetes-native with Terraform infrastructure, horizontal pod autoscaling
- **Observable**: Prometheus metrics, structured logging, gRPC streaming API

## Key Features

| Feature | Description |
|---------|-------------|
| **Black-Scholes Engine** | f32 fast path (~4x speedup), f64 exact for risk |
| **Implied Volatility** | Halley iteration with full convergence fallback |
| **Portfolio Greeks** | Block-STM parallel computation, < 10ms for 500 positions |
| **Risk Gateway** | Position limits, collateral checks, non-copyable resources |
| **Multi-Exchange** | Deribit adapter with trait-based extensibility |
| **ML Integration** | Regime classification, spread optimization, shadow mode |

## Architecture Highlights

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Deribit   │────►│   phixum    │────►│  PostgreSQL │
│   WebSocket │     │   Engine    │     │   (RDS)     │
└─────────────┘     └──────┬──────┘     └─────────────┘
                           │
                    ┌──────┴──────┐
                    │  gRPC API   │
                    └─────────────┘
```

## Quick Links

- [Getting Started](./getting-started/installation) - Installation and first steps
- [Architecture Overview](./architecture/overview) - System design and data flow
- [API Reference](./api/overview) - gRPC, REST, and Rust APIs
- [Contributing](./contributing/guidelines) - Development guidelines

## Technology Stack

| Layer | Technologies |
|-------|--------------|
| **Language** | Rust 1.82+ (async/await, tokio) |
| **Math** | libm, implied-vol, ordered-float |
| **Concurrency** | crossbeam, rayon, arc-swap |
| **Database** | PostgreSQL 16, sqlx |
| **Messaging** | tokio broadcast, crossbeam SPSC |
| **Infrastructure** | Terraform, AWS (EKS, RDS, ECR), Helm |

## Performance Targets

| Metric | Target |
|--------|--------|
| Quote latency | < 1ms (P99) |
| Greeks computation | < 10ms for 500 positions |
| Memory per connection | < 10 MB |
| Throughput | 10k quotes/sec |

## Next Steps

1. [Install phixum](./getting-started/installation)
2. [Run your first backtest](./getting-started/quickstart)
3. [Explore the architecture](./architecture/overview)
