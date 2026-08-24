---
sidebar_position: 1
id: overview
title: API Overview
---

# API Overview

phixum exposes multiple APIs for integration:

- **gRPC API** - Primary API for high-performance streaming
- **REST API** - Simple HTTP endpoints for health and metrics
- **Rust API** - Direct crate usage for custom extensions
- **WebSocket** - Real-time market data streaming

## API Comparison

| API | Protocol | Use Case | Latency |
|-----|----------|----------|---------|
| **gRPC** | HTTP/2 + protobuf | Production trading | < 1ms |
| **REST** | HTTP/1.1 + JSON | Monitoring, health checks | ~10ms |
| **Rust** | In-process | Custom strategies | < 1μs |
| **WebSocket** | WS + JSON | Market data streaming | ~1ms |

## gRPC API

The gRPC API is the primary interface for production use. It uses protocol buffers for efficient serialization and supports streaming for real-time updates.

### Services

| Service | Methods | Description |
|---------|---------|-------------|
| `PortfolioService` | `GetPortfolioGreeks`, `StreamPortfolioGreeks` | Portfolio risk metrics |
| `QuoteService` | `GetQuotes`, `StreamQuotes` | Real-time quotes |
| `TradingService` | `PlaceOrder`, `CancelOrder`, `GetPositions` | Order management |

### Example: Get Portfolio Greeks

```rust
use phixum_grpc::PortfolioServiceClient;

let mut client = PortfolioServiceClient::connect("http://localhost:50051").await?;

let request = tonic::Request::new(PortfolioGreeksRequest {
    underlying: "BTC".to_string(),
});

let response = client.get_portfolio_greeks(request).await?;
println!("Delta: {}", response.into_inner().greeks.delta);
```

### Example: Streaming Quotes

```rust
let mut stream = client
    .stream_quotes(QuoteRequest {
        instrument_id: "BTC-20241227-50000-C".to_string(),
    })
    .await?
    .into_inner();

while let Some(quote) = stream.message().await? {
    println!("Bid: {}, Ask: {}", quote.bid_price, quote.ask_price);
}
```

## REST API

REST endpoints are available for simple operations and monitoring integration.

### Health Check

```bash
GET /health

Response:
{
  "status": "healthy",
  "version": "0.1.0",
  "uptime_secs": 3600,
  "timestamp": "2024-05-27T10:30:00Z"
}
```

### Metrics

```bash
GET /metrics

# Prometheus format
phixum_quote_update_latency_ns_bucket{le="1000000"} 42
phixum_portfolio_delta{underlying="BTC"} 150.5
phixum_active_orders 23
```

### Positions

```bash
GET /api/v1/positions

Response:
{
  "positions": [
    {
      "instrument_id": "BTC-20241227-50000-C",
      "quantity": 5.0,
      "avg_entry_price": 45000.0,
      "unrealized_pnl": 1250.0
    }
  ]
}
```

## Rust API

Direct crate integration for building custom strategies and extensions.

### Example: Computing Greeks

```rust
use phixum_pricing::black_scholes::black_scholes_greeks;

let result = black_scholes_greeks(
    50000.0,  // spot price
    0.05,     // risk-free rate
    0.02,     // cost of carry
    0.60,     // implied volatility
    true,     // is_call
    52000.0,  // strike price
    0.25,     // time to expiry (years)
);

println!("Price: {}", result.price);
println!("Delta: {}", result.delta);
```

### Example: Portfolio Aggregation

```rust
use phixum_strategy::block_stm_greeks::compute_portfolio_greeks_parallel;

let positions = vec![/* positions */];
let portfolio = compute_portfolio_greeks_parallel(&positions);

println!("Net Delta: {}", portfolio.greeks.delta);
println!("Net Gamma: {}", portfolio.greeks.gamma);
println!("Net Vega: {}", portfolio.greeks.vega);
```

## WebSocket API

WebSocket endpoint for real-time market data and order updates.

### Connection

```javascript
const ws = new WebSocket('ws://localhost:50051/ws');

ws.onopen = () => {
  ws.send(JSON.stringify({
    type: 'subscribe',
    channel: 'quotes',
    instruments: ['BTC-20241227-50000-C']
  }));
};

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('Quote:', data);
};
```

### Message Format

```json
{
  "type": "quote_update",
  "timestamp": "2024-05-27T10:30:00.001Z",
  "instrument_id": "BTC-20241227-50000-C",
  "bid": {
    "price": 45000.0,
    "iv": 0.60,
    "size": 5.0
  },
  "ask": {
    "price": 45100.0,
    "iv": 0.61,
    "size": 5.0
  }
}
```

## Authentication

### gRPC

```rust
use tonic::Request;
use tonic::transport::Channel;

let token = "your-api-token";
let mut request = Request::new(PortfolioGreeksRequest::default());
request.metadata_mut().insert("authorization", format!("Bearer {}", token).parse().unwrap());
```

### REST

```bash
curl -H "Authorization: Bearer $TOKEN" \
  http://localhost:50051/api/v1/positions
```

## Rate Limits

| API | Limit | Window |
|-----|-------|--------|
| REST | 1000 | per minute |
| gRPC streaming | 10 | concurrent streams |
| WebSocket | 100 | messages per second |

## Error Handling

### gRPC Status Codes

| Code | Meaning | Action |
|------|---------|--------|
| `OK` | Success | Continue |
| `INVALID_ARGUMENT` | Bad request | Fix request |
| `UNAUTHENTICATED` | Missing/invalid token | Authenticate |
| `PERMISSION_DENIED` | Insufficient permissions | Check ACLs |
| `RESOURCE_EXHAUSTED` | Rate limit hit | Back off |
| `UNAVAILABLE` | Service unavailable | Retry |

### REST Error Format

```json
{
  "error": {
    "code": "INVALID_ARGUMENT",
    "message": "Invalid instrument ID format",
    "details": [
      {
        "field": "instrument_id",
        "issue": "Expected format: BTC-YYYYMMDD-STRIKE-C/P"
      }
    ]
  }
}
```

## Next Steps

- [gRPC API](./grpc) - Detailed gRPC service documentation
- [REST API](./rest) - Complete REST endpoint reference
- [Rust API](./rust) - Crate documentation and examples
