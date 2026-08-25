---
id: grpc
title: gRPC
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-grpc/README.md
---

The gRPC component implements the external API layer for the PHIXUM platform. It hosts a high-speed, binary Protobuf over HTTP/2 service using the Tonic framework, complete with token-based authentication and streaming push APIs.

## Overview

phixum-grpc serves as the gateway for external consumers (like frontend dashboards or remote orchestrators):

* **PHIXUM Service** - tonic service implementing Quote streams, Greeks streams, and order placement endpoints.
* **Authentication Interceptor** - Middleware validating JWT / API-key tokens before granting service access.
* **Types Mapper** - Maps internal domain structures to Protobuf-generated struct definitions.

## How is this module organized?

```
phixum-grpc/src
├── service.rs             # tonic gRPC service implementation
├── auth.rs                # gRPC interceptor for JWT/API key validation
├── types.rs               # Protocol buffer message mapping helpers
└── lib.rs                 # Re-exports and server initialization
```

## Design Principles

* **Streaming Push Architecture**: To supply our UI with real-time portfolio updates, we use server-streaming RPCs (`PortfolioGreeksStream`, `QuoteStream`). Ticker updates are dispatched into a tokio broadcast channel on the hot path, and clients consume it as an async Stream with minimal overhead.
* **Secured Communications**: Leverages custom Tonic interceptors to validate authentication headers. Rejects requests before executing business logic, protecting the hot path from Denial-of-Service attempts.

## Protocol Definitions

The service exposes endpoints defined in Proto3 format:

```protobuf
service PHIXUMService {
  rpc GetGreeksStream(GreeksStreamRequest) returns (stream PortfolioGreeksResponse);
  rpc SubmitOrder(OrderSubmissionRequest) returns (OrderSubmissionResponse);
  rpc StreamQuotes(QuoteStreamRequest) returns (stream QuoteResponse);
}
```
        
