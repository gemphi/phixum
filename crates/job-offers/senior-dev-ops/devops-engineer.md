Senior DevOps Engineer
South Africa
Equal Experts is an innovative consultancy specialising in the delivery of custom software solutions for
blue-chip enterprise and public sector clients across a range of industry sectors. We work on important
projects for our clients, deliver market-leading propositions across the digital, online and mobile
channels, and are recognised for our leadership in the application of agile and lean delivery methods to
assure delivery. We have offices in Australia, India, South Africa, the UK, the EU and the USA.

 

We see operability as a fundamental tenet of our approach to building and delivering software. The
reasoning? The role is not simply about facilitating the continuous delivery of quality software; we focus
on the operational requirements we deliver to ensure that software runs in production, as desired.
Our Operability Engineers draw on all their experience of DevOps practices in what’s a very hands-on,
collaborative role – actively pairing with others to share knowledge and increase the delivery team’s
maturity around Operability.

 

This role involves working in teams that use modern agile technical practices - including continuous
integration and deployment and fast feedback loops - to deliver timely and pragmatic solutions, as well
as helping others to do their jobs in a more effective way.

 

Responsibilities
● Influence, collaborate, and manage expectations with immediate stakeholders and the team.
● Build with consideration for the customer's ability to support and maintain the software.
● Provide support and leadership by mentoring client team members.
● Clearly communicate technical concepts or ideas to any audience.
● Demonstrate strong problem-solving skills and the ability to adapt to changing environments.

 

Required Skills
● Open and capable of pair or mob programming. Can work closely with developers in cross-functional teams.
● Programming language and coding experience (e.g., able to build a simple service with automated tests).
● Strong automation skills, including experience with unit testing and automated testing tools.
● Delivers small pieces of work continuously. Prefers shorter feedback loops and aims for all work to go to production.
● Understands when and why to use a branching strategy and recognizes when a branching strategy has gone too far.
● Strong technical background in build, release, and environments, with experience and expertise in software build tools, CI tools like Jenkins, Gitlab, and Github Actions.
● Strong knowledge of Linux and/or Windows. Comfortable working on the command line.
● Solid understanding of Cloud Computing providers (e.g., AWS, Azure, Google Cloud) and experience with functions, containers, and virtual machines.
● Familiarity with infrastructure provisioning tools (e.g., Terraform, CloudFormation, Azure ARM,Pulumi).
● Understanding of telemetry practices (monitoring, graphing, alerting, anomaly detection) and tools (e.g., Elastic, Grafana, Datadog, Sensu, Prometheus).
● Proficient in network implementation, debugging network issues, and collaborating with networking teams to build and maintain networks.
● Experience running, operating, and supporting software in production.

---

## The DevOps & Operability Role Layer (16 Pillars of PHIXUM)

Below is the detailed articulation of how the Senior DevOps Engineer role intersects with the engineering layers of the `phixum` option trading engine.

### OPR-01 · Workspace & Compilation Management
* **Value Pair**: `phixum-model` ↔ DevOps Build Systems
* **Operability Code**: `OPR-01`
* **Intent**: Optimize Rust cargo workspace structure and compilation parameters to minimize CI feedback loops.
* **Overview**: The DevOps engineer configures the Cargo workspace ([Cargo.toml](file:///c:/Users/phiac/Workspace/gemphi/phixum/Cargo.toml)) and profiles (`profile.release`) to balance build times with runtime optimizations (thin LTO, codegen-units).
* **Role Dynamics**: Collaborates with developers using pair/mob programming to structure sub-crates (such as [phixum-model](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-model)) cleanly, avoiding cyclic dependencies and maximizing parallel compiler throughput.
* **Tooling & Platform Integration**: Configures GitHub Actions CI runners to cache `~/.cargo` and `target/` directories, reducing workflow execution times from minutes to under 30 seconds.

### OPR-02 · Option Pricing & Mathematical Solver Automation
* **Value Pair**: `phixum-pricing` ↔ Automated Validation Pipelines
* **Operability Code**: `OPR-02`
* **Intent**: Automate correctness checks for Greeks computation and IV solver routines.
* **Overview**: Provides testing scaffolding to run property-based tests (proptests) for Black-Scholes formulas and Halley solvers defined in [phixum-pricing](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-pricing).
* **Role Dynamics**: Works with quantitative developers to design pipelines that validate mathematical invariants (like put-call parity) under extreme and adversarial inputs.
* **Tooling & Platform Integration**: Integrates `cargo test` with CI/CD tools to flag mathematical discrepancies or regression warnings before merging into the deployment branches.

### OPR-03 · Network Concurrency & Memory Leak Prevention
* **Value Pair**: `phixum-network` ↔ Memory & Contention Profiling
* **Operability Code**: `OPR-03`
* **Intent**: Monitor and profile lock-free network queues and custom mutex wrappers.
* **Overview**: Investigates thread synchronization behavior of `InfallibleMutex` and `InfallibleRwLock` within [phixum-network](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-network).
* **Role Dynamics**: Pairs with Rust developers to profile memory layouts (e.g. `SmallVec` capacities) and prevent heap allocations on the hot path.
* **Tooling & Platform Integration**: Uses Linux profiling utilities (Valgrind, heaptrack, `perf`) during load testing to detect memory leaks, locking overhead, or thread contention issues.

### OPR-04 · Pre-Trade Risk Limits Dynamic Orchestration
* **Value Pair**: `phixum-risk` ↔ Risk Gateway Governance
* **Operability Code**: `OPR-04`
* **Intent**: Orchestrate safe runtime configuration of pre-trade risk parameters.
* **Overview**: Configures configuration reloading loops for [phixum-risk](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-risk) to safely validate position boundaries (delta, vega, notional) and collateral resources.
* **Role Dynamics**: Mentors team members on applying Move-inspired linear resources (`CollateralResource`) to represent margin in a type-safe manner, ensuring double-spend of collateral is impossible.
* **Tooling & Platform Integration**: Integrates AWS Secrets Manager and ConfigMaps to distribute risk limits securely, triggering config reloads without process restarts.

### OPR-05 · Order Execution Journaling & Durability
* **Value Pair**: `phixum-execution` ↔ Order Manager Auditing
* **Operability Code**: `OPR-05`
* **Intent**: Audit order lifecycle transitions and matching core execution logs.
* **Overview**: Ensures that open orders, fills, and position maps processed by the order manager inside [phixum-execution](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-execution) are logged with strict deterministic schemas.
* **Role Dynamics**: Coordinates with back-office and operations teams to verify that position modifications (net quantities, entry prices) match exchange feeds.
* **Tooling & Platform Integration**: Emits structured JSON logs containing UUID order identifiers, which are forwarded to log aggregators (Elasticsearch/Datadog) for real-time auditability.

### OPR-06 · WebSocket Exchange Connection Resilience
* **Value Pair**: `phixum-deribit` ↔ Venue Stream Telemetry
* **Operability Code**: `OPR-06`
* **Intent**: Achieve high-availability connections to Deribit WebSocket and HTTP APIs.
* **Overview**: Configures network socket parameters, connection keep-alives, and exponential backoff retry algorithms for the exchange adapter in [phixum-deribit](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-deribit).
* **Role Dynamics**: Pairs with network engineers to debug WebSocket disconnects and optimize DNS resolution patterns.
* **Tooling & Platform Integration**: Monitors the Prometheus counter `phixum_ws_reconnects_total` and sets up alerts for high rates of exchange API failures.

### OPR-07 · Market Data Stream Optimization
* **Value Pair**: `phixum-strategy` ↔ Chain Manager Performance
* **Operability Code**: `OPR-07`
* **Intent**: Tune SPSC queues to prevent market tick lag and quote stale cycles.
* **Overview**: Measures queue utilization and backpressure on the SPSC crossbeam channels feeding the option chain manager inside [phixum-strategy](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-strategy).
* **Role Dynamics**: Collaborates with developers to test lock-free atomic pointer swaps (`ArcSwap`) under massive throughput loads (10k+ ticks/sec).
* **Tooling & Platform Integration**: Collects OS network card metrics, tuning UDP/TCP buffer sizes on AWS nodes hosting the live option stream.

### OPR-08 · Quoting Latency Telemetry
* **Value Pair**: `phixum-strategy` ↔ Latency SLOs
* **Operability Code**: `OPR-08`
* **Intent**: Keep quoting update latency under the 1 millisecond target.
* **Overview**: Instruments the quote engine cycle in [phixum-strategy](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-strategy) with nanosecond-resolution timers to capture performance metrics.
* **Role Dynamics**: Guides the team on identifying and eliminating latency-inducing system calls or synchronization points on the hot path.
* **Tooling & Platform Integration**: Records `phixum_quote_update_latency_ns` histograms, exposing P50, P95, and P99 metrics, and configuring Prometheus alerts for latency spikes.

### OPR-09 · Volatility Surface Model Fallback Operations
* **Value Pair**: `phixum-strategy` ↔ VolSurface Health
* **Operability Code**: `OPR-09`
* **Intent**: Track spline interpolation performance and alert on mathematical fallback states.
* **Overview**: Assures operational safety of the cubic spline surface grid within the strategy module, ensuring that failures in spline solver nodes trigger fallback modes without halting the system.
* **Role Dynamics**: Promotes collaborative peer reviews on how the trading engine behaves under data gaps (e.g. fewer than 3 active strikes).
* **Tooling & Platform Integration**: Traces spline fallback events using custom metric flags, triggering PagerDuty incidents when the surface degrades to flat-line values.

### OPR-10 · Three-Phase Commit Persistence Operations
* **Value Pair**: `phixum-persistence` ↔ Database Operability
* **Operability Code**: `OPR-10`
* **Intent**: Scale PostgreSQL connection pooling and optimize WAL recovery procedures.
* **Overview**: Automates database migration rollouts (`sqlx::migrate!`) and WAL (write-ahead log) fallback mechanisms in [phixum-persistence](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-persistence).
* **Role Dynamics**: Pairs with database administrators to optimize the HotStuff-style three-phase commit staging parameters for trades.
* **Tooling & Platform Integration**: Measures connection pool metrics (using sqlx metrics), provisions AWS RDS PostgreSQL instance sizing, and monitors the database CPU/IOPS limits.

### OPR-11 · gRPC Interface Protection & Network Security
* **Value Pair**: `phixum-grpc` ↔ gRPC Security & Gateway Operations
* **Operability Code**: `OPR-11`
* **Intent**: Secure public options data streaming and enforce bearer token authorization.
* **Overview**: Configures tonic gRPC HTTP/2 server sockets, TLS certificates, and auth interceptors inside [phixum-grpc](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-grpc).
* **Role Dynamics**: Mentors engineering members on the operational characteristics of streaming RPC connections, configuring keep-alives to prevent idle load-balancer dropouts.
* **Tooling & Platform Integration**: Configures K8s ingress resources for TLS termination, load balancing, and client token verification.

### OPR-12 · Prometheus Metrics & Custom Histograms
* **Value Pair**: `observability` ↔ Telemetry Infrastructure
* **Operability Code**: `OPR-12`
* **Intent**: Expose real-time telemetry endpoints and organize alerting infrastructure.
* **Overview**: Builds the Hyper listener endpoint in the node entry point to expose Prometheus registry counters and histograms.
* **Role Dynamics**: Works across functional boundaries to ensure that every new system feature is accompanied by standard operability metrics.
* **Tooling & Platform Integration**: Packages Grafana dashboard definitions as code, configuring Prometheus scrapers to query metrics at 1-second intervals.

### OPR-13 · Operating System Optimization & Thread Pinning
* **Value Pair**: `phixum-node` ↔ OS Performance Tuning
* **Operability Code**: `OPR-13`
* **Intent**: Pin high-priority async tasks to dedicated CPU cores to eliminate context-switching.
* **Overview**: Operates and validates the `core_affinity` thread allocations within the main runtime supervisor of [phixum-node](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-node).
* **Role Dynamics**: Educates the team on low-latency OS scheduling, Linux RT kernels, and isolating CPU cores from background tasks.
* **Tooling & Platform Integration**: Configures Kubernetes node configurations with CPU manager policies to grant dedicated CPU cores to the container.

### OPR-14 · MLOps & Model Promotion Infrastructure
* **Value Pair**: `phixum-ml` ↔ Model Registry Operations
* **Operability Code**: `OPR-14`
* **Intent**: Automate S3-backed model promotions and shadow mode evaluations.
* **Overview**: Automates model registry storage pipelines and shadow-mode tracking in [phixum-ml](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-ml), computing shadow PnL stats.
* **Role Dynamics**: Pairs with machine learning engineers to manage model artifact registries and ensure rollback policies work correctly.
* **Tooling & Platform Integration**: Integrates the S3 client using the AWS SDK, provisioning S3 bucket versioning and bucket IAM permissions.

### OPR-15 · Backtesting Sandbox Pipeline Operations
* **Value Pair**: `phixum-research` ↔ Simulation Infrastructure
* **Operability Code**: `OPR-15`
* **Intent**: Manage Parquet tick-data lakes and CLI training pipelines.
* **Overview**: Automates CLI backtesting commands (`phixum-research`) and manages ingestion workflows for historical Deribit ticks.
* **Role Dynamics**: Assists quant researchers in setting up reproducible local simulation runs using the sandbox execution adapter.
* **Tooling & Platform Integration**: Sets up workflows to pull large datasets from AWS S3, parquet storage systems, and schedules automated weekly model retraining.

### OPR-16 · Cloud Infrastructure & Automated Pipelines
* **Value Pair**: `infra/terraform` ↔ Automated CI/CD
* **Operability Code**: `OPR-16`
* **Intent**: Package, provision, and deploy the entire trading stack continuously.
* **Overview**: Manages the multi-stage Docker builds, [infra/terraform](file:///c:/Users/phiac/Workspace/gemphi/phixum/infra/terraform) modules (EKS, VPC, RDS, ECR, IAM), [helm/phixum](file:///c:/Users/phiac/Workspace/gemphi/phixum/helm/phixum) charts, and Kubernetes YAML manifests.
* **Role Dynamics**: Mentors the client engineering team on cloud deployment patterns, secure IAM boundaries (IRSA), and GitOps deployment techniques.
* **Tooling & Platform Integration**: Sets up GitHub Actions deployment workflows with manual approval steps for production, horizontal pod autoscalers (HPA), and pod disruption budgets (PDB).
