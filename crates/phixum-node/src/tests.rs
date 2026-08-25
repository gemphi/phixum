use crate::config::PhixumConfig;
use crate::runtime::RuntimePlan;

#[test]
fn default_config_is_valid() {
    let config = PhixumConfig::default();
    assert!(config.validate().is_ok());
}

#[test]
fn runtime_plan_uses_config_values() {
    let config = PhixumConfig::default();
    let plan = RuntimePlan::from_config(&config);
    assert_eq!(plan.metrics_port, config.metrics_port);
}
