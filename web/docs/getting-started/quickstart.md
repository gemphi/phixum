---
sidebar_position: 2
id: quickstart
title: Quick Start
---

# Quick Start

Get phixum running and execute your first backtest in under 5 minutes.

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';

## 1. Start the Node

<Tabs>
  <TabItem value="binary" label="Binary" default>

```bash
# Run with default configuration
./target/release/phixum-node

# Or with custom config
./target/release/phixum-node --config config/production.toml
```

  </TabItem>
  <TabItem value="docker" label="Docker">

```bash
# Run official Phixum node container
docker run -d --name phixum-node \
  -p 50051:50051 \
  -v $(pwd)/config:/etc/phixum \
  ghcr.io/gemphi/phixum:latest
```

  </TabItem>
  <TabItem value="cargo" label="Cargo">

```bash
# Run directly from source workspace
cargo run -p phixum-node --release
```

  </TabItem>
</Tabs>

You should see output like:
```
[2024-05-27T10:30:00Z INFO  phixum_node] Starting phixum v0.1.0
[2024-05-27T10:30:00Z INFO  phixum_node] Configuration loaded from config/default.toml
[2024-05-27T10:30:00Z INFO  phixum_node] Connected to PostgreSQL
[2024-05-27T10:30:01Z INFO  phixum_node] Deribit WebSocket connected
[2024-05-27T10:30:02Z INFO  phixum_node] gRPC server listening on 0.0.0.0:50051
[2024-05-27T10:30:02Z INFO  phixum_node] System ready
```

## 2. Check Health

```bash
# Health check endpoint
curl http://localhost:50051/health

# Response:
{
  "status": "healthy",
  "version": "0.1.0",
  "uptime_secs": 120
}
```

## 3. Query Portfolio Greeks

Using the gRPC API:

```bash
# Install grpcurl if not already installed
# brew install grpcurl (macOS)
# or download from https://github.com/fullstorydev/grpcurl

grpcurl -plaintext localhost:50051 list

# Query portfolio Greeks
grpcurl -plaintext -d '{"underlying": "BTC"}' \
  localhost:50051 phixum.PortfolioService/GetPortfolioGreeks
```

## 4. Run a Backtest

```bash
# Run backtest with historical data
cargo run --release --bin phixum-research -- backtest \
  --input data/historical_ticks.parquet \
  --config config/backtest.toml \
  --output results/backtest_001.json
```

Expected output:
```
[2024-05-27T10:35:00Z INFO  phixum_research] Loading historical data...
[2024-05-27T10:35:02Z INFO  phixum_research] Running backtest: 2024-01-01 to 2024-01-31
[2024-05-27T10:35:30Z INFO  phixum_research] Backtest complete
[2024-05-27T10:35:30Z INFO  phixum_research] Total PnL: $12,450.50
[2024-05-27T10:35:30Z INFO  phixum_research] Sharpe Ratio: 1.85
[2024-05-27T10:35:30Z INFO  phixum_research] Max Drawdown: -3.2%
```

## 5. View Metrics

Open Prometheus metrics:

```bash
curl http://localhost:9090/metrics
```

Key metrics to watch:
- `phixum_quote_update_latency_ns` - Quote latency
- `phixum_portfolio_delta` - Net delta exposure
- `phixum_active_orders` - Number of open orders
- `phixum_fill_count` - Fills per second

## 6. Generate Quotes

The quote engine automatically generates two-sided quotes based on:
- Mid implied volatility
- Risk limits (delta, vega, notional)
- Market regime (low/med/high volatility)

View current quotes via gRPC:

```bash
grpcurl -plaintext -d '{"instrument_id": "BTC-20241227-50000-C"}' \
  localhost:50051 phixum.QuoteService/GetQuotes
```

## Next Steps

- [Configuration](./configuration) - Customize trading parameters
- [Architecture](../architecture/overview) - Understand the system design
- [API Reference](../api/overview) - Explore the full API

## Common Commands

```bash
# Check logs
tail -f /var/log/phixum/phixum.log

# Run with debug logging
RUST_LOG=debug ./target/release/phixum-node

# Test configuration
./target/release/phixum-node --config config/test.toml --dry-run
```
