# Quickstart

This guide boots a Phixum node against simulated exchange data and runs a delta-neutral quoting strategy end to end.

## 1. Configure the Node

Create `config/node.toml`:

```toml
[node]
instance_id = "quickstart-01"
environment = "sandbox"

[adapters.sim]
venue = "SIM"
```

## 2. Launch

```bash
cargo run -p phixum-node -- --config config/node.toml
```

The node boots the event bus, market data pipeline, order book engine, and risk layer in dependency order. Readiness is reported on the health endpoint at `http://127.0.0.1:8080/health`.

## 3. Attach a Strategy

```bash
cargo run -p phixum-cli -- strategy start delta-neutral-quoter \
  --instrument BTC-OPTIONS --venue SIM
```

Quotes appear in the event stream immediately:

```bash
cargo run -p phixum-cli -- stream orders --venue SIM
```

## 4. Inspect State

```bash
cargo run -p phixum-cli -- portfolio snapshot
cargo run -p phixum-cli -- risk limits
```

## Next Steps

- [Delta-Neutral Quoter Tutorial](../tutorials/delta_neutral_quoter.md) — full strategy walkthrough.
- [Backtesting Walkthrough](../tutorials/backtesting_tutorial.md) — replay historical data through the same engine.
- [Concepts](../concepts/index.md) — actors, order books, risk, and execution semantics.
