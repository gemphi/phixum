---
id: grpc
title: gRPC Reference
---

The gRPC server serves Protobuf over HTTP/2 using Tonic:

* **PortfolioService**: Streams portfolio-level Greeks exposures (`StreamPortfolioGreeks`).
* **QuoteService**: Streams real-time market maker quote states.
* **TradingService**: Validates, manages, and routes order execution requests.
