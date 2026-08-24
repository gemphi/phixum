//! phixum-node - binary entry point: config loading, system wiring, and graceful shutdown.

mod config;
mod runtime;

#[cfg(test)]
mod tests;

use tokio::sync::watch;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,phixum_node=debug".into()),
        )
        .init();

    let config = config::phixumConfig::default();
    config
        .validate()
        .map_err(|errors| anyhow::anyhow!("invalid config: {}", errors.join(", ")))?;
    let plan = runtime::RuntimePlan::from_config(&config);
    tracing::info!(
        grpc = %plan.grpc_listen_addr,
        metrics = plan.metrics_port,
        collateral = plan.initial_collateral_usd,
        "phixum-node trading daemon starting"
    );

    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let _ = shutdown_tx.send(true);
        }
    });

    runtime::run_engine(config, shutdown_rx).await
}

