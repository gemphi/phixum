use crate::config::phixumConfig;
use crate::runtime::RuntimePlan;

#[test]
fn default_config_is_valid() {
    let config = phixumConfig::default();
    assert!(config.validate().is_ok());
}

#[test]
fn runtime_plan_uses_config_values() {
    let config = phixumConfig::default();
    let plan = RuntimePlan::from_config(&config);
    assert_eq!(plan.metrics_port, config.metrics_port);
}
