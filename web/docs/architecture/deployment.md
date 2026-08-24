---
id: deployment
title: Deployment Architecture
---

The deployment tree follows standard cloud-native designs:

* **Infrastructure**: Provisioned with Terraform (VPC, IAM, EKS, RDS, ECR).
* **Orchestration**: Deployed to Amazon EKS using Helm charts.
* **Observability**: Exposes real-time Prometheus scrapers for latency histograms and portfolio Greeks tracking.
