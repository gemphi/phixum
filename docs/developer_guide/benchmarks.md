# Benchmarking & Latency Profiling

PHIXUM includes built-in micro-benchmarks to ensure that changes to the analytical pricing and quoting pipelines do not degrade sub-microsecond latency targets.

---

## 1. Running the Research Benchmark Suite

```bash
cargo run --release --bin phixum-research
```

---

## 2. SLA Performance Target Matrix

| Component / Subsystem | Measured Micro-Latency | Target Threshold | Status |
| :--- | :---: | :---: | :---: |
| **Black-Scholes Analytical Hot Path** | **70.24 ns** | $< 100\text{ ns}$ | ✅ PASSED |
| **Rayon Greeks (10,000 Strikes)** | **0.060 ms** | $< 10.0\text{ ms}$ | ✅ PASSED |
| **Quoting & Pre-Trade Risk Engine** | **2,249,048 quotes/sec** | $> 10,000\text{ quotes/sec}$ | ✅ PASSED |
| **Halley IV Solver (Converged)** | **319.10 ns** | $< 500\text{ ns}$ | ✅ PASSED |
