---
sidebar_position: 1
id: installation
title: Installation
---

# Installing phixum

This guide will walk you through installing phixum from source or using Docker.

## Prerequisites

### System Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| OS | Linux (Ubuntu 22.04+) | Linux (Ubuntu 24.04) |
| CPU | 4 cores | 8+ cores |
| RAM | 8 GB | 16+ GB |
| Disk | 50 GB SSD | 100+ GB NVMe |
| Network | 100 Mbps | 1 Gbps |

### Software Requirements

- **Rust** 1.82 or later ([rustup.rs](https://rustup.rs))
- **PostgreSQL** 16 ([postgresql.org](https://postgresql.org))
- **Docker** 24.0+ (optional, for containerized deployment)
- **Git** 2.40+

## Option 1: Build from Source

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
rustc --version  # Should show 1.82.0 or later
```

### 2. Install System Dependencies

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install -y \
    build-essential \
    pkg-config \
    libssl-dev \
    libpq-dev \
    git
```

**macOS:**
```bash
brew install openssl postgresql pkg-config
```

### 3. Clone and Build

```bash
git clone https://github.com/phixum/phixum.git
cd phixum

# Build release binary
cargo build --release --bin phixum-node

# The binary will be at:
# ./target/release/phixum-node
```

### 4. Verify Installation

```bash
./target/release/phixum-node --version
```

## Option 2: Docker

### Using Pre-built Image

```bash
# Pull from ECR (requires AWS credentials)
docker pull 123456789012.dkr.ecr.eu-west-1.amazonaws.com/phixum:latest

# Or build locally
docker build -t phixum:latest .
```

### Running with Docker

```bash
docker run -d \
  --name phixum \
  -p 50051:50051 \
  -p 9090:9090 \
  -v $(pwd)/config:/app/config \
  -e PHIXUM_DERIBIT_API_KEY=$API_KEY \
  -e PHIXUM_DERIBIT_API_SECRET=$API_SECRET \
  phixum:latest
```

## Option 3: Kubernetes (Helm)

### Prerequisites

- Kubernetes cluster (EKS, GKE, or local)
- Helm 3.12+
- kubectl configured

### Install

```bash
# Add the Helm repository
helm repo add phixum https://phixum.github.io/charts
helm repo update

# Install with default values
helm install phixum phixum/phixum

# Or install with custom values
helm install phixum phixum/phixum -f my-values.yaml
```

See [Kubernetes Deployment](../deployment/kubernetes) for detailed configuration.

## Database Setup

### PostgreSQL Configuration

```bash
# Create database
createdb phixum

# Run migrations (if using sqlx migrate)
cargo sqlx migrate run
```

### Connection String

```
postgres://user:password@localhost:5432/phixum?sslmode=require
```

## Next Steps

- [Quick Start Guide](./quickstart) - Run your first backtest
- [Configuration](./configuration) - Customize phixum settings
- [Architecture Overview](../architecture/overview) - Understand the system

## Troubleshooting

### Build Errors

**Error: `linker 'cc' not found`**
```bash
# Ubuntu/Debian
sudo apt install build-essential

# macOS
xcode-select --install
```

**Error: `libpq not found`**
```bash
# Ubuntu/Debian
sudo apt install libpq-dev

# macOS
brew install postgresql
```

### Runtime Errors

**Error: `Permission denied`**
```bash
# Ensure binary is executable
chmod +x ./target/release/phixum-node
```

**Error: `Database connection failed`**
- Verify PostgreSQL is running: `sudo systemctl status postgresql`
- Check connection string in config
- Ensure firewall allows port 5432
