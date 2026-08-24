# Multi-stage build for phixum trading engine
# Stage 1: Builder
FROM rust:1.82-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

# Build release binary
RUN cargo build --release --bin phixum-node

# Stage 2: Runtime
FROM debian:bookworm-slim AS runtime

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

# Copy binary and config
COPY --from=builder /app/target/release/phixum-node /usr/local/bin/
COPY --from=builder /app/crates/phixum-node/config ./config

# Create non-root user
RUN useradd -m -u 1000 phixum && \
    chown -R phixum:phixum /app
USER phixum

# Expose gRPC and metrics ports
EXPOSE 50051 9090

ENTRYPOINT ["phixum-node"]
CMD ["--config", "/app/config/default.toml"]
