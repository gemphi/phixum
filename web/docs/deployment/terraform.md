---
id: terraform
title: Terraform IaC
---

The infrastructure is defined as a clean tree of reusable Terraform modules:

* **`vpc`**: Isolated subnets across multiple availability zones.
* **`eks`**: Managed EKS cluster for container execution.
* **`rds`**: Multi-AZ PostgreSQL database for crash-resilient fill storage.
* **`ecr`**: Private container registries.
