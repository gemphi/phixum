use super::*;

#[test]
fn regime_classifier_uses_configured_thresholds() {
    let classifier = RegimeClassifier::new(RegimeThresholds {
        low_vol_max: 40.0,
        med_vol_max: 80.0,
    });
    assert_eq!(classifier.classify(20.0), MarketRegime::LowVol);
    assert_eq!(classifier.classify(60.0), MarketRegime::MedVol);
    assert_eq!(classifier.classify(90.0), MarketRegime::HighVol);
}

#[test]
fn registry_promotes_active_model() {
    let mut registry = ModelRegistry::new();
    registry.promote(ModelArtifact {
        name: "spread".to_string(),
        version: "v1".to_string(),
        uri: "s3://models/spread/v1".to_string(),
    });
    assert_eq!(registry.active().unwrap().version, "v1");
}
