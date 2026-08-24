# Interview Preparation Guide - Senior DevOps & Operability Engineer

This guide is designed to fully prepare you for Senior DevOps / Platform / Operability roles at companies like **Equal Experts** and **Zepz**, drawing directly from the architectural realities of the **PHIXUM** trading engine workspace.

---

## 1. Core Competency & Mindset Overview

* **The Operability Philosophy:** At these companies, DevOps is not just about building pipelines; it is about *operability* (ensuring software runs smoothly and supportably in production). You must emphasize that you pair with developers to increase the team's operational maturity ("you build it, you run it").
* **Agile & Continuous Delivery:** Focus on short feedback loops, small/frequent deployments to production, trunk-based development, and robust branching strategies.
* **Beginner's Mindset / Curiosity:** Be ready to talk about how you identify inefficiencies, question legacy configurations, and simplify complex infrastructures.

---

## 2. Preparing for the 16 Pillars of PHIXUM Operability

In your technical interviews, draw on your experience setting up and operating these **16 DevOps/Operability pillars** inside the PHIXUM workspace:

| Pillar | Focus Area | What to Explain in the Interview |
| :--- | :--- | :--- |
| **OPR-01** | **Workspace & Compilation** | How you configure Cargo workspace builds and compile profiles (e.g., LTO, codegen units) to balance runtime optimization with fast CI build times. |
| **OPR-02** | **Pricing Validation** | Automating correctness pipelines for math solver routines (e.g., Black-Scholes). How you set up CI gates running property-based tests (proptests). |
| **OPR-03** | **Network & Memory Profiling** | Debugging thread synchronization overhead and memory footprint (using Valgrind, `perf`, or heaptrack) on hot-path locking mechanisms. |
| **OPR-04** | **Pre-Trade Risk Gateway** | Dynamically reloading risk configurations (collateral boundaries) via ConfigMaps/Secrets Manager without restarting high-availability services. |
| **OPR-05** | **Execution Auditing** | Building structured JSON audit trails for order lifecycle events and ensuring seamless forwarding to log aggregators (ELK/Datadog). |
| **OPR-06** | **Exchange Resilience** | Tuning TCP socket keep-alives, connection retries, and exponential backoffs for low-latency WebSocket APIs (e.g., Deribit). |
| **OPR-07** | **Market Data Optimization** | Tuning SPSC (single-producer single-consumer) queues and networking card UDP/TCP buffer sizes to prevent market tick feed lag. |
| **OPR-08** | **Latency Telemetry** | Instrumenting operations with nanosecond-resolution timers to publish latency metrics and track P50/P99 latency budgets. |
| **OPR-09** | **Model Fallback Operations** | Managing system degradation. If the cubic spline solver lacks data inputs, the platform dynamically falls back to linear models without crashing. |
| **OPR-10** | **Database Scale & Recovery** | Configuring PostgreSQL connection pools, scaling read replicas, and optimizing database WAL (write-ahead log) recoverability. |
| **OPR-11** | **gRPC Gateways** | Setting up secure HTTP/2 streams using tonic/gRPC, managing mutual TLS (mTLS), and handling idle connection timeouts. |
| **OPR-12** | **Telemetry Infrastructure** | Packaging Grafana dashboards as code and setting up Prometheus scrapes at tight intervals for immediate anomaly alerting. |
| **OPR-13** | **OS Optimization** | Tuning Linux kernels, isolating CPU cores, and pinning high-priority tasks using `core_affinity` to minimize context switches. |
| **OPR-14** | **Artifact Promotions** | Automating registry promotion scripts and verifying system behavior in a "shadow mode" using live data alongside production. |
| **OPR-15** | **Simulation Pipelines** | Orchestrating large parquet data files, managing simulation storage, and automating scheduled model training pipelines. |
| **OPR-16** | **Cloud & Deployments** | Writing robust Terraform modules, managing Kubernetes Helm charts, and building secure AWS IAM boundaries (IRSA). |

---

## 3. Top Technical Scenarios & Interview Q&As

### Q1: How do you optimize slow and expensive CI/CD pipelines?
* **Answer Strategy:** Speak about workspace caching, parallelization, and build tool optimizations.
* **Sample Response:** *"In our Rust-based trading workspace (PHIXUM), build times were initially a bottleneck due to large dependencies. I configured GitHub Actions CI runners to cache target directories and `~/.cargo` dependencies, which decreased feedback cycles from minutes to under 30 seconds. Additionally, I structured the Cargo workspace to isolate independent crates (like `phixum-model` and `phixum-pricing`), allowing the compiler to maximize CPU parallelization, and adjusted the release build profiles (e.g., using Thin LTO and optimizing codegen units) to balance build latency against executable runtime speed."*

### Q2: How do you handle a scenario where a production database or critical API experiences high latency or connection dropouts?
* **Answer Strategy:** Discuss connection pooling, connection timeouts, retries, and fallback systems.
* **Sample Response:** *"I approach this at multiple layers. First, on the network adapter side, I ensure sockets use appropriate keep-alives and implement exponential backoff retry algorithms to handle transient network blips. For databases, I tune SQL connection pools (like SQLx pool settings in PHIXUM) and configure read replicas. If a critical service starts failing or lacks input data, I ensure we have soft fallbacks. For instance, when our options pricing engine loses active market strikes and cannot compute cubic splines, it drops back to linear interpolation (`OPR-09`). This prevents system panics and allows quoting to continue under degraded states."*

### Q3: Explain how you manage Infrastructure as Code (IaC) safely in a team of developers.
* **Answer Strategy:** Mention modularity, state locking, pull request automation (Atlantis), and security audits.
* **Sample Response:** *"I write modular, reusable Terraform configurations, keeping cloud boundaries clean. To coordinate changes within a team, I use GitOps tools like Atlantis. Atlantis runs plan/apply directly on GitHub pull requests and locks the Terraform state during reviews. This prevents race conditions or configuration drift. I also integrate automated security checking (like tfsec or Checkov) and utilize IAM Roles for Service Accounts (IRSA) on EKS to ensure Kubernetes pods have only the exact AWS permissions they need."*

### Q4: How do you handle telemetry and alerting to avoid alert fatigue?
* **Answer Strategy:** Highlight SLOs/SLAs, alert aggregation, and actionable alerts.
* **Sample Response:** *"I define Service Level Objectives (SLOs) and alert on error-budget burns rather than raw CPU spikes. Alerts must be actionable. I deploy Prometheus and Grafana, configure Prometheus histograms for latency telemetry (e.g. tracking P99 cycle metrics), and use tools like Datadog/PagerDuty for alert routing. If an anomaly occurs, it triggers an alert with a runbook link; if it's a non-critical event, it is logged as a metric for daily review to avoid waking engineers up unnecessarily."*

---

## 4. Key Questions to Ask the Interviewer
* *"How does the engineering team pair with the DevOps/Platform team to share operational ownership?"*
* *"What is your branching and deployment cadence? Do developers deploy their own changes to production?"*
* *"What is your biggest bottleneck in the current Kubernetes deployment and monitoring stack?"*
