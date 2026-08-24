# OPR-14 · MLOps & Model Promotion Infrastructure

## Motivation
Modern market-making strategies utilize machine learning models to dynamically optimize quoting spreads and skew adjustments based on real-time market regimes. Deploying and updating these models presents unique operational risks. If a corrupt model or incorrect model weights file is promoted to production, it could cause the engine to misquote or halt. Implementing an automated MLOps promotion pipeline and staging registry ensures model changes are safely validated before going live.

## Industry Best Practices
1. **Versioned Model Registries**: Storing model weights and parameters in structured registries (e.g. cloud storage buckets or MLflow) with unique versioning and fast rollback capabilities.
2. **Shadow Mode Deployment**: Running new models in parallel with active production systems, logging hypothetical outputs and performance metrics without routing orders to the exchange.
3. **Automated Promotion Thresholds**: Enforcing quantitative checks (such as Sharpe ratio improvement or backtesting criteria) in CI/CD before allowing a model to be promoted to production.

## Decisions & Justification in PHIXUM
* **S3-Backed Model Registry**: The model registry in [phixum-ml](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-ml) stores trained models in AWS S3 buckets structured by environment:
  `s3://phixum-models/{env}/{model_name}/{version}/`
  This configuration supports instant model rollback to a previous stable version.
* **Operational Shadow Mode**: PHIXUM supports shadow trading. The engine loads model-derived parameters in parallel with live configuration, computing hypothetical quotes and writing PnL differentials to the database `shadow_pnl` table without submitting actual exchange orders.
* **Automated Weekly Training Pipelines**: GitHub Actions runs automated weekly workflows to train models on PostgreSQL transaction history, evaluate candidate models against baselines, and promote them to staging if the Sharpe ratio improves by more than 5%.

## Operational Gains
* **Risk-Protected Model Upgrades**: Evaluating models in shadow mode for a validation window ensures mathematical stability under live market conditions before routing capital.
* **Automated Model Rollbacks**: Corrupt model parameters can be rolled back to the previous stable release version via CLI in seconds.
