# phixum Helm Chart

Helm chart for deploying phixum trading engine to Kubernetes.

## Prerequisites

- Kubernetes 1.27+
- Helm 3.12+
- AWS EKS cluster (or compatible)

## Installation

```bash
# Add the repository (if published)
helm repo add phixum https://phixum.github.io/charts

# Install with default values
helm install phixum phixum/phixum

# Install with custom values
helm install phixum phixum/phixum -f my-values.yaml

# Upgrade
helm upgrade phixum phixum/phixum
```

## Local Development

```bash
# Install from local directory
helm upgrade --install phixum ./helm/phixum \
  --set image.tag=latest \
  --set secrets.deribit.apiKey=your-key \
  --set secrets.deribit.apiSecret=your-secret \
  --set secrets.database.url=postgres://user:pass@host/db

# Dry run to check rendered templates
helm template phixum ./helm/phixum

# Debug installation
helm upgrade --install phixum ./helm/phixum --debug --dry-run
```

## Configuration

### Required Values

```yaml
secrets:
  deribit:
    apiKey: ""      # Base64 encoded API key
    apiSecret: ""  # Base64 encoded API secret
  database:
    url: ""        # Base64 encoded database URL
```

### Trading Configuration

```yaml
config:
  trading:
    enabled: true
    symbols: ["BTC-USD", "ETH-USD"]
    max_positions: 100
  
  risk:
    max_delta: 100000.0
    max_vega: 50000.0
    max_notional: 1000000.0
    initial_collateral_usd: 1000000.0
  
  grpc:
    listen_addr: "0.0.0.0:50051"
  
  metrics:
    prometheus_port: 9090
```

### Resource Allocation

```yaml
resources:
  limits:
    cpu: 2000m      # 2 cores for trading
    memory: 4Gi
  requests:
    cpu: 1000m
    memory: 2Gi

autoscaling:
  enabled: true
  minReplicas: 2
  maxReplicas: 10
  targetCPUUtilizationPercentage: 70
```

## Secrets Management

### Option 1: Helm Values (Development)

```bash
# Base64 encode secrets
echo -n "your-api-key" | base64
echo -n "your-api-secret" | base64
echo -n "postgres://user:pass@host/db" | base64

# Add to values.yaml
```

### Option 2: External Secrets Operator (Production)

```yaml
# Use AWS Secrets Manager
cat > values-external.yaml <<EOF
secrets:
  deribit:
    apiKey: ""
    apiSecret: ""
  database:
    url: ""

extraManifests:
  - apiVersion: external-secrets.io/v1beta1
    kind: ExternalSecret
    metadata:
      name: phixum-deribit
    spec:
      secretStoreRef:
        kind: ClusterSecretStore
        name: aws-secrets-manager
      target:
        name: phixum-deribit
      data:
        - secretKey: api-key
          remoteRef:
            key: phixum/deribit
            property: api-key
EOF

helm upgrade --install phixum ./helm/phixum -f values-external.yaml
```

## Monitoring

### Prometheus Metrics

```yaml
# values.yaml
serviceMonitor:
  enabled: true
  namespace: monitoring
  interval: 15s
```

### Grafana Dashboard

Import dashboard from `infra/grafana/dashboards/phixum.json`

Key metrics:
- `phixum_quote_update_latency_ns` — P99 latency
- `phixum_portfolio_delta` — Net delta
- `phixum_active_orders` — Open orders count
- `phixum_fill_count` — Fills per second

## Troubleshooting

### Pod not starting

```bash
# Check events
kubectl describe pod -l app=phixum

# Check logs
kubectl logs -l app=phixum --tail=100

# Check configmap
kubectl get configmap phixum-config -o yaml
```

### High latency

```bash
# Check resource usage
kubectl top pod -l app=phixum

# Check HPA
kubectl get hpa phixum-hpa

# Profile CPU
cargo flamegraph --bin phixum-node
```

## Uninstallation

```bash
helm uninstall phixum
```

## Chart Development

```bash
# Lint chart
helm lint ./helm/phixum

# Package chart
helm package ./helm/phixum

# Generate documentation
helm-docs ./helm/phixum
```
