---
id: docker
title: Docker Containerization
---

PHIXUM is packaged as a single, lightweight multi-stage container:

```dockerfile
# Build stage
FROM rust:1.82 AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Execution stage
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/phixum-node .
CMD ["./phixum-node"]
```
