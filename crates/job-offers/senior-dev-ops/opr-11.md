# OPR-11 · gRPC Interface Protection & Network Security

## Motivation
Quantitative research systems, risk dashboards, and third-party tools connect to the options trading engine via the gRPC API to consume real-time Greeks, spot prices, and order fills. These APIs must be secured; unauthorized access to live positions or system controls exposes the firm to data leaks or malicious trading actions. Implementing secure transport layer encryption and client authorization ensures that only verified clients can connect to the engine.

## Industry Best Practices
1. **Transport Layer Security (TLS)**: Encrypting all API traffic using TLS (or mutual TLS) to protect sensitive quantitative data in transit.
2. **Metadata Token Authentication**: Validating credentials (such as bearer tokens) passed in the metadata headers of gRPC requests.
3. **HTTP/2 Connection Management**: Setting TCP keep-alives and load-balancing parameters to support long-lived server-streaming RPCs.

## Decisions & Justification in PHIXUM
* **Bearer Token Validation Interceptor**: The server inside [phixum-grpc](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-grpc) implements an authentication interceptor. Every request must include an `Authorization: Bearer <token>` metadata header, which is validated against a list of allowed tokens from the configuration:
  ```rust
  fn intercept(req: Request<()>) -> Result<Request<()>, Status> {
      // Validates bearer token against whitelist config
  }
  ```
* **TLS Transport Encryption**: The gRPC server supports TLS encryption out of the box. If a certificate and private key path are provided in the configuration, TLS is enabled on the server socket.
* **HTTP/2 Keep-Alives**: Keep-alive parameters are configured on the gRPC listener to prevent firewalls or load balancers from dropping long-lived streams (e.g., `StreamQuotes` or `StreamPortfolioGreeks`).

## Operational Gains
* **Protected API Endpoints**: Quantitative researchers and operators authenticate securely to access positions and metrics.
* **Network Traffic Encryption**: TLS encryption prevents sniffing of proprietary Greeks data and execution flows over local networks.
