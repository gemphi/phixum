# phixum Infrastructure

Terraform-managed AWS infrastructure for the phixum trading engine.

## Architecture

- **VPC**: Multi-AZ VPC with public and private subnets
- **EKS**: Kubernetes cluster with managed node groups (t3.xlarge)
- **RDS**: PostgreSQL 16 with Multi-AZ for production
- **ECR**: Container registry with lifecycle policies
- **IAM**: IRSA roles for pod identity

## Quick Start

```bash
cd infra/terraform

# Initialize
terraform init

# Plan staging
terraform plan -var-file=environments/staging.tfvars

# Apply staging
terraform apply -var-file=environments/staging.tfvars

# Apply production (manual approval)
terraform apply -var-file=environments/production.tfvars
```

## Structure

```
terraform/
├── backend.tf          # S3 backend configuration
├── main.tf            # Root module composition
├── variables.tf       # Input variables
├── outputs.tf         # Output values
├── modules/           # Reusable modules
│   ├── vpc/          # VPC, subnets, NAT
│   ├── eks/          # EKS cluster, node groups
│   ├── rds/          # PostgreSQL RDS
│   ├── ecr/          # Container registry
│   └── iam/          # IRSA roles
└── environments/
    ├── staging.tfvars
    └── production.tfvars
```

## State Management

- **Backend**: S3 with DynamoDB locking
- **State Files**: `s3://phixum-terraform-state-{env}/phixum/terraform.tfstate`
- **Lock Table**: `phixum-terraform-locks-{env}`

## Environments

| Environment | EKS Nodes | RDS | Notes |
|-------------|-----------|-----|-------|
| staging     | 2x t3.large | db.t3.micro (single-AZ) | Auto-deploy on merge |
| production  | 3-10x t3.xlarge | db.r6g.large (Multi-AZ) | Manual approval |
