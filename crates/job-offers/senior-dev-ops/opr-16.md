# OPR-16 · Cloud Infrastructure & Automated Pipelines

## Motivation
High-performance options trading platforms consist of multiple runtime components (trading nodes, database engines, metrics gateways, and ML pipelines) that must operate reliably. Manual server setup and ad-hoc application deployments introduce human errors and drift across environments (such as staging and production). To guarantee scalability and reproducibility, the entire infrastructure stack and deployment workflows are automated using Infrastructure as Code (IaC) and container orchestration.

## Industry Best Practices
1. **Infrastructure as Code (IaC)**: Automating the setup of networks, Kubernetes clusters, databases, and permissions using declarative code (e.g. Terraform) stored in version control.
2. **State Management Locks**: Running IaC tools using remote backend locks (such as DynamoDB locking with S3 buckets) to prevent concurrent executions from corrupting infrastructure state.
3. **Container Orchestration**: Managing deployments using Kubernetes, configuring resource limits, node affinity, and scaling policies (HPA) to scale pods based on traffic and system load.

## Decisions & Justification in PHIXUM
* **Terraform Modules Layout**: The codebase includes [infra/terraform](file:///c:/Users/phiac/Workspace/gemphi/phixum/infra/terraform) configurations partitioned into reusable modules:
  - `vpc`: Sets up public and private subnets across multiple availability zones.
  - `eks`: Deploys the Kubernetes cluster using `t3.xlarge` nodes for high-priority trading containers.
  - `rds`: Provisions a PostgreSQL 16 database (Multi-AZ for production reliability).
  - `iam`: Enforces least-privilege IAM policies using IRSA (IAM Roles for Service Accounts).
* **Helm Deployment Packaging**: The application is packaged using [helm/phixum](file:///c:/Users/phiac/Workspace/gemphi/phixum/helm/phixum) charts, which mount default TOML configuration structures via Kubernetes ConfigMaps and source credentials from Kubernetes Secrets.
* **Kubernetes Stability Policies**: Pod deployments include:
  - `HorizontalPodAutoscaler` (HPA) targets to scale application pods based on CPU usage and quoting latency metrics.
  - `PodDisruptionBudget` (PDB) targets specifying `minAvailable: 1` to prevent trading gaps during node maintenance.
  - `NetworkPolicy` parameters restricting ingress access to the gRPC API port (`50051`).

## Operational Gains
* **Reproducible Deployments**: New development or staging environments can be provisioned in minutes using Terraform variables.
* **Zero-Downtime Upgrades**: Kubernetes rolling upgrades and PDB rules ensure that new versions of the trading node are deployed without interrupting ongoing quoting operations.
