# Mock Interview Guide - Senior DevOps & Operability Engineer

This document contains exactly **32 role-specific questions and detailed answers** designed to prepare you for interviews at **Equal Experts** and **Zepz**, drawing directly from the operability realities of the **PHIXUM** trading engine workspace.

---

## Technical & Systems Architecture (Questions 1 - 10)

### Q1: Can you describe your approach to structuring and managing Infrastructure as Code (IaC) in a team?
**Answer:** I write clean, modular Terraform configurations to separate resources by concern (e.g., separating foundation networking from cluster configuration like EKS). In a collaborative team, I configure **Terraform Atlantis** integrated with GitHub Actions. When a developer submits a pull request, Atlantis runs `terraform plan` and prints the output in the PR. It applies state locks, preventing configuration drift. Once the PR is approved, Atlantis executes `terraform apply` directly, keeping state files in AWS S3 with state locking handled via DynamoDB.

### Q2: What is the benefit of using an ingress controller like Istio over standard Kubernetes Ingress?
**Answer:** While standard K8s Ingress is a simple routing layer, **Istio Ingress Gateway** acts as a service mesh entry point. It provides advanced traffic routing features (e.g., canary rollouts, blue-green deployments, rate limiting, and circuit breaking) and secure TLS termination. Inside the cluster, Istio's sidecar injection (Envoy proxy) enables mutual TLS (mTLS) by default for all service-to-service communication, giving us fine-grained access control policies without needing to manage authentication inside application code.

### Q3: How do you handle AWS IAM permissions inside a Kubernetes cluster securely?
**Answer:** I avoid using hardcoded IAM user keys or assigning broad IAM roles to K8s node instances. Instead, I implement **IAM Roles for Service Accounts (IRSA)**. This involves associating an OIDC provider with the EKS cluster. We then create AWS IAM roles with minimal privileges and define trust relationships with specific Kubernetes service accounts. When a pod is deployed with that service account, EKS injects temporary AWS credentials into the pod container, ensuring that only the specific container has access to resources like S3 or RDS.

### Q4: Explain the difference between linear resources (like Move-inspired tokens) and standard configurations, and how you manage their security parameters.
**Answer:** Linear resources are code constructs that cannot be duplicated or deleted silently (such as representing margin or collateral in a ledger). In PHIXUM, we implement this type-safety in backend logic (like `CollateralResource` in `phixum-risk`). As a DevOps engineer, I enforce platform-level security around these engines: I run security scanning in CI to prevent memory exploits, configure strict RBAC boundaries to limit who can trigger risk configuration changes, and isolate execution runtimes.

### Q5: How do you configure Kubernetes workloads to autoscale effectively during traffic spikes?
**Answer:** I configure a combination of the **Horizontal Pod Autoscaler (HPA)** and **Cluster Autoscaler** (or AWS Karpenter). The HPA is set up to track target CPU and Memory utilization (typically 70%). When metrics cross this threshold, HPA spawns new pods. If the existing nodes lack capacity to host the new pods, the Cluster Autoscaler requests EC2 instances from AWS. I also define **Pod Disruption Budgets (PDB)** to ensure that at least a minimum percentage of pods remain active during maintenance or node drains.

### Q6: How do you ensure high-availability and connection resilience for real-time WebSocket streams in production?
**Answer:** I set up container keep-alives and TCP socket configurations on the operating system level, ensuring the application retries failed connections using exponential backoff (as done in the `phixum-deribit` adapter). On the load balancer layer, I configure connection draining and disable strict idle timeouts to prevent the load balancer from terminating silent sockets. I also set up Prometheus gauges to monitor WebSocket connection status and alert when reconnection rates spike.

### Q7: Describe your approach to database scaling, connection pooling, and replication.
**Answer:** I scale database access by establishing a dedicated connection pooler (like pgBouncer for PostgreSQL) and using sqlx connection pools in application code. I configure read replicas on AWS RDS to offload heavy read queries from the primary node. In addition, I optimize database WAL (write-ahead log) archiving and replication streams, and monitor pool metrics to adjust pool sizes dynamically, ensuring the database handles transaction loads without running out of file descriptors.

### Q8: What are the main challenges when managing multi-stage Docker builds for production services?
**Answer:** The primary challenges are image size, build caching, and security vulnerabilities. I resolve this by using **multi-stage Dockerfiles**. In the builder stage, I install compile-time dependencies, run linters, and build the binary (e.g., using Cargo for Rust). In the final runner stage, I copy only the compiled binary into a minimal, distroless image or alpine runner. This keeps the image size under 50MB, eliminates dev dependencies from production, and reduces the container attack surface.

### Q9: How do you design secure and resilient VPC subnet layouts for Kubernetes clusters?
**Answer:** I design VPCs with three tiers of subnets across at least three Availability Zones (AZs): **Public Subnets** (hosting only external ALB ingress controllers), **Private Subnets** (hosting Kubernetes node groups and internal microservices), and **Isolated Subnets** (with no internet access, hosting databases and Cache instances). Traffic between subnets is controlled using Network Access Control Lists (NACLs) and Security Groups. Outbound internet access from private subnets is routed through NAT Gateways located in the public subnets.

### Q10: What is gRPC, and how do you secure gRPC streams inside Kubernetes?
**Answer:** gRPC is a high-performance, low-latency RPC framework using HTTP/2 and Protocol Buffers. To secure gRPC streams (such as public quote streams in `phixum-grpc`), I implement mutual TLS (mTLS) to encrypt transport payloads. In Kubernetes, I use Istio to terminate incoming external TLS connections at the gateway, and then route traffic inside the service mesh using mTLS sidecars. I also implement token validation interceptors on the gRPC server to authorize incoming calls.

---

## Coding, Build Automation & CI/CD (Questions 11 - 18)

### Q11: How do you optimize compiler configurations and Rust workspace caching to speed up CI pipelines?
**Answer:** In the PHIXUM workspace (`OPR-01`), I configure the Cargo profiles in `Cargo.toml`. For CI runs, we balance fast compile times with checks. For production releases, we use Thin LTO (Link-Time Optimization) and configure `codegen-units = 1` to optimize execution performance. In the GitHub Actions workflow, I integrate `swatinem/rust-cache` to cache local cargo registries, registry indices, and targets. This reduces compilation feedback cycles on PRs from several minutes to under 30 seconds.

### Q12: How do you write automated tests for infrastructure-as-code or deployment scripts?
**Answer:** I validate Terraform configurations using static analysis tools like `terraform validate`, `tflint`, and security scanners like `tfsec`. For integration testing, I write tests using **Terratest** (in Go). Terratest spins up the real infrastructure in a temporary AWS sandbox account, executes validation HTTP requests or SSH tests to verify the deployment, and then runs `terraform destroy` to tear down the environment, ensuring the code works end-to-end.

### Q13: Write a simple script (Python or shell) that runs as a cron job to check EKS node memory usage and alerts if usage exceeds 85%.
**Answer:**
```python
import subprocess
import json
import requests

def check_node_memory():
    # Fetch node metrics in JSON format
    cmd = "kubectl get --raw /apis/metrics.k8s.io/v1beta1/nodes"
    result = subprocess.run(cmd.split(), capture_code=True, text=True)
    if result.returncode != 0:
        print("Error fetching metrics:", result.stderr)
        return
    
    data = json.loads(result.stdout)
    for node in data['items']:
        name = node['metadata']['name']
        # Extract memory usage and capacity
        mem_usage = int(node['usage']['memory'].replace('Ki', ''))
        # Compare usage against thresholds
        print(f"Node {name} memory usage: {mem_usage} Ki")
        # In a real script, query capacity and send Slack webhook alert if > 85%
```

### Q14: How do you implement trunk-based development and secure branching strategies in a Git workflow?
**Answer:** I enforce a **Trunk-Based Development** model where developers commit to short-lived feature branches and merge into `main` frequently. I implement branch protection rules on `main` that require: (1) successful completion of the CI build and test pipeline, (2) code review approval by at least one peer, and (3) clean linear Git history (no merge commits, requiring squash merges). Deployments to staging are triggered automatically on merges to `main`, and production deployments are managed via Git tags with manual approval approvals.

### Q15: How do you handle configuration distribution and secret management for microservices?
**Answer:** I separate configuration parameters from secrets. General application configurations are stored in Kubernetes ConfigMaps. Sensitive secrets (like database credentials, API keys) are managed in **AWS Secrets Manager**. We use the **External Secrets Operator (ESO)** in Kubernetes, which syncs secrets from AWS Secrets Manager directly into K8s Secrets. This prevents secrets from being committed to Git or stored in plaintext, and allows automatic rotation of credentials.

### Q16: How do you automate mathematical verification checks inside a CI pipeline?
**Answer:** I integrate automated property-based testing (like `proptest` in Rust) into our CI suite. For example, to verify option pricing calculators (`OPR-02`), the CI run executes tests across thousands of randomized mathematical inputs (volatility, strike price, time-to-expiry) to verify model invariants like put-call parity. The CI pipeline will reject the merge if any input causes a solver regression, panic, or numerical divergence.

### Q17: What is GitOps, and how do you configure it using ArgoCD?
**Answer:** GitOps is an operational model where Git is the single source of truth for infrastructure and application state. Using **ArgoCD**, we define K8s manifests in a Git repository (like Helm charts in `helm/phixum`). ArgoCD runs inside the cluster, constantly comparing the live state against the Git repo. If a change is merged to Git, ArgoCD automatically applies the changes (syncing the cluster). If a manual change is made to the cluster (drift), ArgoCD detects it and alerts or automatically reverts the manual changes.

### Q18: How do you design multi-stage deployment environments (Dev, Staging, Production) securely?
**Answer:** I isolate environments at the cloud provider account level. Dev, Staging, and Production are hosted in separate, isolated AWS accounts under AWS Organizations. This limits the blast radius of any config errors. I manage resource provisioning using Terraform workspaces, passing environment-specific variables. In Kubernetes, I use separate clusters for Dev/Staging and Production, ensuring that production clusters have no cross-environment connections or shared databases.

---

## Debugging, Troubleshooting & Operations (Questions 19 - 26)

### Q19: Walk through how you debug a memory leak or thread contention issues on a production host.
**Answer:** I begin by checking system resource utilization using tools like `top` or `htop`. To identify memory leaks on the application level, I run profiling tools like **Valgrind (Massif)**, **heaptrack**, or `perf` inside a staging replica with simulated traffic. For thread contention (like lock issues in `phixum-network` queues), I capture a core dump or use `gdb` to inspect thread backtraces. I also monitor lock wait-time metrics via Prometheus to pinpoint which mutexes are causing blocks.

### Q20: Explain how a cubic spline pricing model fails and how you manage this failure operational state.
**Answer:** A cubic spline interpolation algorithm (like in options pricing, `OPR-09`) requires at least three active data points (strikes) to converge. If market updates drop or exchange feeds disconnect, the cubic spline solver can fail, yielding NaN values or arithmetic panics. In PHIXUM, the system implements a dual-interpolation fallback: if strikes drop below 3, the engine drops back to linear interpolation. In the DevOps layer, I trace these fallback states as operational metrics. If the model drops to fallback mode, we trigger PagerDuty alerts to investigate feed issues without stopping our live quoting.

### Q21: What do you do when a production Kubernetes pod is stuck in `CrashLoopBackOff`?
**Answer:** I troubleshoot this sequentially:
1. Run `kubectl describe pod <pod_name>` to check the events log and verify resource limits, volume mounts, or health check failures.
2. Run `kubectl logs <pod_name> --previous` to inspect the application logs before the last crash.
3. If logs are empty, it is usually an environment entrypoint error (missing config file or permission issue). I run a temporary debugging container inside the namespace or check the host's kernel system logs (`dmesg`) to rule out Out-Of-Memory (OOM) kills.

### Q22: How do you set up SLOs, SLAs, and error budgets for high-frequency trading platforms?
**Answer:** I define Service Level Indicators (SLIs) for key operations. For example, in PHIXUM, the SLI is "the percentage of quote cycles completing in under 1ms." The Service Level Objective (SLO) is set to 99.9% of quote cycles meeting this SLI. This grants us a monthly "error budget" of 0.1% slow cycles. If our error budget burns too fast (monitored via Prometheus histograms tracking latency, `OPR-08`), it triggers high-priority pager alerts. If we exhaust the budget, we halt feature deployments to focus on performance and stability.

### Q23: How do you optimize operating system configurations for low-latency network applications?
**Answer:** To eliminate scheduling latency and context-switching overhead on our hosts, I implement several OS optimizations (`OPR-13`). I configure Kubernetes CPU manager policies to assign dedicated CPU cores to the container. Within the container runtime, we pin high-priority execution threads to specific cores using CPU affinity (`core_affinity`). Additionally, I tune the Linux network stack (enabling TCP BBR congestion control, increasing UDP/TCP socket receive/send buffers) and isolate cores from background OS interrupts.

### Q24: What is your incident management protocol during a production outage?
**Answer:** I follow a structured protocol:
1. **Identify & Triage:** Acknowledge the PagerDuty alert and check metrics dashboards to verify the scope.
2. **Assign Roles:** One engineer acts as Incident Commander (leading resolution), and another acts as Communications Lead (updating stakeholders hourly).
3. **Mitigate:** Focus on restoring service immediately (e.g., rolling back the latest deployment, increasing pod counts, or switching database primaries). Do not debug root causes during mitigation.
4. **Post-Mortem:** Once stable, conduct a blameless post-mortem to document timelines, root causes, and schedule preventative tasks.

### Q25: How do you troubleshoot high latency on database queries inside a microservice architecture?
**Answer:** I use distributed tracing (like OpenTelemetry and Jaeger) to trace API requests across microservices. This pinpoint if the delay is database-specific. I check the database engine CPU, I/O operations, and connection pool saturation metrics. In the database, I inspect `pg_stat_activity` to find long-running transactions or table locks. Once identified, I optimize the query, add indexes, or cache the result.

### Q26: How do you design and execute dry-run deployments or shadow mode evaluations?
**Answer:** I configure shadow mode deployment pipelines (`OPR-14`). When a new model or pricing algorithm is released, we deploy it in a container alongside the production container. The shadow pod receives a replicated stream of live market data from Kafka. It processes the calculations and records shadow trades to a sandbox database. However, its order submission client is blocked from writing to the exchange. We monitor the shadow container's performance, stability, and shadow P&L metrics in Grafana for a week before promoting it to production.

---

## Behavioral & Team Leadership (Questions 27 - 32)

### Q27: Equal Experts emphasizes pair and mob programming. How do you approach this as a DevOps engineer?
**Answer:** I see pairing as a powerful way to share knowledge and bridge the gap between development and operations. When building a new pipeline, writing Terraform manifests, or debugging network issues, I pair with developers. One drives (writes code) and the other navigates (reviews, checks assumptions, and suggests ideas). This ensures that developers understand the infrastructure their code runs on, and we build systems with operational requirements in mind from day one.

### Q28: How do you handle a situation where a developer wants to merge code that violates operational standards?
**Answer:** I approach this constructively. I explain *why* the standard exists (e.g., explaining how omitting resource limits on a container can cause the host node to run out of memory and crash other services). Instead of simply blocking the PR, I pair with the developer to add the required configurations. I also automate these checks in the CI pipeline using linters, policy-as-code (like Open Policy Agent or Conftest), ensuring that compliance checks are objective and catch issues before review.

### Q29: Tell me about a time you had to mentor a developer or team member on cloud infrastructure.
**Answer:** During my time at Dimension Data, several application developers had limited container experience. I organized weekly hands-on workshops where we paired to containerize their local workflows. I set up clean, standardized Docker Compose templates and taught them how to debug containers. This removed local configuration bottlenecks, accelerated onboarding times for new engineers by 80%, and gave them the confidence to debug their own deployment pipelines.

### Q30: How do you manage expectations with stakeholders when proposing a major infrastructure refactoring?
**Answer:** I present the proposal in terms of business outcomes rather than purely technical terms. Instead of saying "we need to migrate to K8s because it's better," I explain: "Migrating to Kubernetes will automate scaling, reduce our monthly cloud bill by 30% through improved resource utilization, and cut our deployment cycle times from minutes to seconds." I present a phased migration plan that minimizes downtime, and get alignment on staging tests before shifting production traffic.

### Q31: Give an example of a mistake you made in a deployment or configuration, and what you learned from it.
**Answer:** Early in my career, I manually applied a security group update on a staging AWS console, forgetting to update our Terraform repository. A week later, a routine Terraform pipeline run destroyed the manual changes, blocking our QA access. This taught me to enforce strict GitOps principles: all changes must go through code. I blocked console write permissions for our accounts, ensuring that all resource modifications are managed through peer-reviewed pull requests.

### Q32: How do you handle high pressure when production is down and stakeholders are demanding updates?
**Answer:** I maintain calm by following our incident response protocol. I isolate myself or the responding engineers from active stakeholder messaging, directing all communication through a dedicated communications lead. We focus on restoring the system (e.g., executing a rollback) rather than immediate root cause analysis. Having predefined runbooks and automated rollbacks in our CI/CD pipelines reduces decision-making stress, allowing us to restore services in a structured, repeatable manner.
