---
sidebar_position: 3
id: configuration
title: Configuration
---

# Configuration

phixum is configured via TOML files with environment variable overrides.

## Configuration Sources

Configuration is loaded in order of precedence (last wins):

1. Default values compiled into the binary
2. `config/default.toml` file
3. Environment-specific file (e.g., `config/production.toml`)
4. Environment variables (prefixed with `PHIXUM_`)

## Default Configuration

```toml
# config/default.toml

[trading]
enabled = true
symbols = ["BTC-USD", "ETH-USD"]
max_positions = 100
quote_interval_ms = 100

[risk]
max_delta = 100000.0
max_vega = 50000.0
max_gamma = 10000.0
max_theta = -50000.0
max_notional = 1000000.0
initial_collateral_usd = 1000000.0

[exchange]
name = "deribit"
http_url = "https://www.deribit.com/api/v2"
ws_url = "wss://www.deribit.com/ws/api/v2"

[grpc]
listen_addr = "0.0.0.0:50051"
max_concurrent_streams = 100

[metrics]
prometheus_port = 9090
enabled = true

[persistence]
enabled = true
database_url = "postgres://localhost:5432/phixum"
connection_pool_size = 10
commit_batch_size = 100

[ml]
enabled = true
model_refresh_interval_secs = 3600
shadow_mode_enabled = true
spread_model_path = "models/spread_model.pkl"
regime_classifier_path = "models/regime_classifier.pkl"

[logging]
level = "info"
format = "json"
output = "stdout"
```

## Environment Variables

Any configuration field can be overridden via environment variables:

```bash
# Format: PHIXUM_<section>_<key>
export PHIXUM_TRADING_ENABLED=false
export PHIXUM_RISK_MAX_DELTA=50000.0
export PHIXUM_EXCHANGE_WS_URL="wss://test.deribit.com/ws/api/v2"
export PHIXUM_PERSISTENCE_DATABASE_URL="postgres://user:pass@host/db"
export PHIXUM_LOGGING_LEVEL="debug"
```

## Configuration Validation

phixum validates configuration at startup and reports all errors:

```bash
$ ./phixum-node --config config/production.toml
Error: Configuration validation failed

  [trading.max_positions] must be positive, got: 0
  [risk.max_delta] exceeds recommended limit: 500000.0 > 100000.0 (warning)
  [persistence.database_url] invalid format: missing password
```

## Production Configuration

```toml
# config/production.toml

[trading]
enabled = true
symbols = ["BTC-USD", "ETH-USD", "SOL-USD"]
max_positions = 500
quote_interval_ms = 50

[risk]
max_delta = 500000.0
max_vega = 250000.0
max_notional = 5000000.0
initial_collateral_usd = 5000000.0

[exchange]
name = "deribit"
http_url = "https://www.deribit.com/api/v2"
ws_url = "wss://www.deribit.com/ws/api/v2"

[persistence]
enabled = true
connection_pool_size = 20
commit_batch_size = 500

[ml]
enabled = true
model_refresh_interval_secs = 1800
shadow_mode_enabled = false
```

## Kubernetes ConfigMap

When deploying to Kubernetes, configuration is mounted as a ConfigMap:

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: phixum-config
data:
  default.toml: |
    [trading]
    enabled = true
    symbols = ["BTC-USD", "ETH-USD"]
    # ...
```

Secrets (API keys, passwords) are stored in Kubernetes Secrets:

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: phixum-secrets
type: Opaque
data:
  deribit-api-key: <base64-encoded>
  deribit-api-secret: <base64-encoded>
```

## Configuration Reference

### Trading Section

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | bool | true | Enable trading |
| `symbols` | string[] | ["BTC-USD"] | Symbols to trade |
| `max_positions` | int | 100 | Maximum positions per symbol |
| `quote_interval_ms` | int | 100 | Quote generation interval |

### Risk Section

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `max_delta` | float | 100000.0 | Maximum net delta (USD) |
| `max_vega` | float | 50000.0 | Maximum net vega |
| `max_gamma` | float | 10000.0 | Maximum net gamma |
| `max_theta` | float | -50000.0 | Maximum net theta |
| `max_notional` | float | 1000000.0 | Maximum notional exposure |
| `initial_collateral_usd` | float | 1000000.0 | Starting collateral |

### Exchange Section

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `name` | string | "deribit" | Exchange name |
| `http_url` | string | - | REST API URL |
| `ws_url` | string | - | WebSocket URL |

See [Deployment](../deployment/docker) for container-specific configuration.
