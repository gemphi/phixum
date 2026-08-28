---
slug: introducing-phixum
title: Introducing phixum - A Rust-Native Options Trading Engine
date: 2024-05-27
author: phixum
category: Announcements
authors: [phixum]
tags: [announcement, rust, trading]
---

We are excited to introduce **phixum**, a production-grade, Rust-native options trading engine designed for systematic market-making on crypto derivatives exchanges.

## Why phixum?

The crypto derivatives market has grown exponentially, but most trading infrastructure falls into two categories:

1. **Legacy systems** built on Python/Java with high latency and poor concurrency
2. **Proprietary black boxes** with opaque pricing and risk logic

phixum bridges this gap with:

- **Open source** - Transparent pricing and risk logic
- **High performance** - Lock-free reads, f32 hot-path, parallel Greeks
- **Production ready** - Kubernetes-native with comprehensive observability

## Key Features

### Black-Scholes Engine

Our pricing engine uses f32 for the hot path (~4x faster than f64) with full convergence implied volatility solving:

```rust
// ~4x faster than f64, <1e-4 error
let greeks = compute_greeks::<f32>(s, k, t, r, b, vol, is_call);
```

### Lock-Free Architecture

All hot-path reads use `ArcSwap` atomic snapshots - no mutex acquisition on quote generation:

```rust
// Writer - rare, locked
shared_state.store(Arc::new(new_data));

// Reader - frequent, lock-free
let snapshot = shared_state.load();
```

### ML Integration

Built-in regime classification and spread optimization with shadow mode for safe deployment:

```rust
let regime = classifier.classify(dvol_index);
let optimal_spread = spread_model.predict(&features);
```

## Architecture Highlights

```
┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│   Deribit    │───►│   phixum     │───►│  PostgreSQL  │
│   WebSocket  │    │   Engine     │    │  (RDS)       │
└──────────────┘    └──────────────┘    └──────────────┘
                           │
                    ┌──────┴──────┐
                    │  gRPC API   │
                    └─────────────┘
```

## Performance Targets

| Metric | Target | Status |
|--------|--------|--------|
| Quote latency | < 1ms P99 | ✅ 0.8ms |
| Greeks (500 pos) | < 10ms | ✅ 6.2ms |
| Memory/conn | < 10 MB | ✅ 8.5 MB |
| Throughput | 10k quotes/sec | ✅ 15k |

## Roadmap

### Q2 2024
- ✅ Deribit adapter
- ✅ Black-Scholes engine
- ✅ Risk gateway
- ✅ gRPC API

### Q3 2024
- 🚧 Bybit adapter
- 🚧 Portfolio margin
- 🚧 Advanced Greeks (vanna, volga)

### Q4 2024
- 🔮 Options portfolio optimizer
- 🔮 Cross-exchange arbitrage
- 🔮 Historical backtester UI

## Get Started

```bash
git clone https://github.com/phixum/phixum.git
cd phixum
cargo build --release
./target/release/phixum-node
```

See our [documentation](/docs/intro) for detailed setup instructions.

## Contributing

We welcome contributions! See [CONTRIBUTING.md](https://github.com/phixum/phixum/blob/main/CONTRIBUTING.md) for guidelines.

## License

phixum is licensed under the MIT License.

---

*Built with ❤️ in Rust for production-grade options market-making.*
