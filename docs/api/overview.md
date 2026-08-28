# phixum API Documentation

## gRPC Services

### PortfolioService

```protobuf
service PortfolioService {
  rpc GetPortfolioGreeks(PortfolioGreeksRequest) returns (PortfolioGreeks);
  rpc StreamPortfolioGreeks(PortfolioGreeksRequest) returns (stream PortfolioGreeks);
}

message PortfolioGreeksRequest {
  string underlying = 1;  // "BTC", "ETH", or empty for all
}

message PortfolioGreeks {
  double pnl = 1;
  Greeks greeks = 2;
  int64 ts_event = 3;
}

message Greeks {
  double delta = 1;
  double gamma = 2;
  double vega = 3;
  double theta = 4;
  double rho = 5;
}
```

### QuoteService

```protobuf
service QuoteService {
  rpc GetQuotes(QuoteRequest) returns (QuotesResponse);
  rpc StreamQuotes(QuoteRequest) returns (stream QuoteUpdate);
}

message QuoteRequest {
  string instrument_id = 1;
}

message QuoteUpdate {
  string instrument_id = 1;
  double bid_price = 2;
  double ask_price = 3;
  double bid_iv = 4;
  double ask_iv = 5;
  int64 ts_event = 6;
}
```

### TradingService

```protobuf
service TradingService {
  rpc PlaceOrder(OrderRequest) returns (OrderResponse);
  rpc CancelOrder(CancelRequest) returns (CancelResponse);
  rpc GetPositions(PositionsRequest) returns (PositionsResponse);
}

message OrderRequest {
  string instrument_id = 1;
  Side side = 2;
  OrderType order_type = 3;
  double quantity = 4;
  optional double price = 5;
}

enum Side {
  BUY = 0;
  SELL = 1;
}

enum OrderType {
  MARKET = 0;
  LIMIT = 1;
}
```

## REST Endpoints

### Health Check

```
GET /health

Response:
{
  "status": "healthy",
  "version": "0.1.0",
  "uptime_secs": 3600
}
```

### Metrics

```
GET /metrics

Prometheus format:
# HELP phixum_quote_update_latency_ns Quote update latency
# TYPE phixum_quote_update_latency_ns histogram
phixum_quote_update_latency_ns_bucket{le="1000000"} 42
phixum_quote_update_latency_ns_bucket{le="5000000"} 100

# HELP phixum_portfolio_delta Portfolio net delta
# TYPE phixum_portfolio_delta gauge
phixum_portfolio_delta{underlying="BTC"} 150.5
```

## Rust API (Crate Documentation)

See [docs.rs/phixum](https://docs.rs/phixum) for full Rust API documentation.

### Example: Computing Greeks

```rust
use phixum_pricing::black_scholes::black_scholes_greeks;

// Compute Greeks for a BTC call option
let result = black_scholes_greeks(
    50000.0,  // spot price
    0.05,     // risk-free rate (5%)
    0.02,     // cost of carry (2%)
    0.60,     // implied volatility (60%)
    true,     // is_call
    52000.0,  // strike price
    0.25,     // time to expiry (3 months)
);

println!("Price: {}", result.price);
println!("Delta: {}", result.delta);
println!("Gamma: {}", result.gamma);
println!("Vega: {}", result.vega);
println!("Theta: {}", result.theta);
```

### Example: Portfolio Greeks Aggregation

```rust
use phixum_model::PortfolioGreeks;
use phixum_strategy::block_stm_greeks::compute_portfolio_greeks_parallel;

// Compute portfolio Greeks in parallel
let positions = vec![/* positions */];
let portfolio_greeks = compute_portfolio_greeks_parallel(&positions);

println!("Net Delta: {}", portfolio_greeks.greeks.delta);
println!("Net Gamma: {}", portfolio_greeks.greeks.gamma);
println!("Net Vega: {}", portfolio_greeks.greeks.vega);
```
