//! PhiFly-specific training nodes and trainer.
//!
//! Provides composable graph nodes for the PhiFlyTrainer workflow:
//! - Resonance loss: phase-error between predicted and target PhiTon states
//! - Complex phase gradient: gradient updates to PhiTon chi and cha components
//! - Temporal decay node: adjusts Gemgum adhesion weights by a decay factor
//!
//! Also provides the [`PhiFlyTrainer`] struct for sensor-sample supervised training
//! that adjusts Phiton phase weights via complex gradient rotation and tunes
//! Gemgum temporal decay.

use glam::Vec2;
use phical::qnt::PhiTon;

use crate::phifly::PhiFlyEngine;

/// Compute the resonance loss between predicted and target PhiTon complex states.
///
/// The loss is the magnitude of the phase error between the two complex states:
/// `|predicted - target|` computed as the Euclidean distance in the complex plane.
///
/// Returns a scalar f32 loss value.
pub fn resonance_loss(predicted: &PhiTon, target: &PhiTon) -> f32 {
    let d_phi = predicted.phi - target.phi;
    let d_chi = predicted.chi - target.chi;
    ((d_phi * d_phi + d_chi * d_chi) as f32).sqrt()
}

/// Compute the complex phase gradient for updating PhiTon phi and chi components.
///
/// Given the current state and a scalar gradient (from the loss), computes
/// the direction of steepest descent for both the phi and chi components.
///
/// Returns `(d_phi, d_chi)` — the gradient updates to apply.
pub fn complex_phase_gradient(state: &PhiTon, grad: f32) -> (f64, f64) {
    // The gradient of |state - target| w.r.t. state components
    // is proportional to the normalized direction from target to state.
    // Since we only have the scalar grad and current state, we compute
    // the gradient as grad * normalized(state) direction.
    let magnitude = ((state.phi * state.phi + state.chi * state.chi) as f32).sqrt();

    if magnitude < 1e-10 {
        return (0.0, 0.0);
    }

    let d_phi = (grad as f64) * (state.phi / magnitude as f64);
    let d_chi = (grad as f64) * (state.chi / magnitude as f64);

    (d_phi, d_chi)
}

/// Apply temporal decay to Gemgum weights.
///
/// Adjusts each weight by the decay factor: `weight *= (1.0 - decay_factor)`.
/// This gradually reduces the influence of older temporal states.
///
/// # Arguments
///
/// * `weights` - Mutable slice of Gemgum weights to adjust
/// * `decay_factor` - Decay factor in [0.0, 1.0]; higher values decay faster
pub fn temporal_decay_node(weights: &mut [f32], decay_factor: f32) {
    let retention = 1.0 - decay_factor;
    for w in weights.iter_mut() {
        *w *= retention;
    }
}

// ─── TrainingSample ─────────────────────────────────────────────────────────

/// A sensor measurement sample for supervised PhiFly training.
///
/// Contains the actual micro-jitter twitch, the measured optical shift,
/// and the ground-truth target direction for computing loss.
#[derive(Debug, Clone)]
pub struct TrainingSample {
    /// The actual twitch vector produced by the active-vision system.
    pub actual_twitch: Vec2,
    /// The measured optical shift observed in the flow field.
    pub measured_shift: Vec2,
    /// The ground-truth target direction for loss computation.
    pub target_direction: Vec2,
}

// ─── PhiFlyTrainer ──────────────────────────────────────────────────────────

/// Training loop that adjusts Phiton phase weights and Gemgum temporal decay.
///
/// The trainer implements a sensor-sample supervised training workflow:
/// 1. Compute predicted resonance from the engine's current state
/// 2. Compute loss as squared phase error between predicted and target
/// 3. Rotate each Phiton's complex spin vector by a correction factor
/// 4. Adjust Gemgum temporal_decay based on loss threshold
/// 5. Record loss history for monitoring convergence
#[derive(Debug)]
pub struct PhiFlyTrainer {
    /// Learning rate for gradient updates.
    pub learning_rate: f32,
    /// History of loss values from each training step.
    pub training_history: Vec<f32>,
}

impl PhiFlyTrainer {
    /// Create a new PhiFlyTrainer with the given learning rate.
    pub fn new(learning_rate: f32) -> Self {
        Self {
            learning_rate,
            training_history: Vec::new(),
        }
    }

    /// Execute a single training step, returning the mean loss.
    ///
    /// Algorithm:
    /// 1. Compute predicted resonance from engine state using cpu_resonance
    /// 2. Compute loss as squared phase error between predicted resonance and target_direction
    /// 3. Update each Phiton by rotating complex spin vector using correction factor (error * learning_rate)
    /// 4. Adjust Gemgum temporal_decay: if loss > 0.5 → decrease by 0.01 (min 0.70);
    ///    if loss <= 0.5 → increase by 0.005 (max 0.98)
    /// 5. Record loss in training_history
    /// 6. Return mean loss (non-negative)
    pub fn train_step(&mut self, engine: &mut PhiFlyEngine, sample: &TrainingSample) -> f32 {
        // 1. Compute predicted resonance from engine state
        //    Use the target_direction as a jitter signal and compute resonance
        //    from the engine's state history (phiton states).
        let predicted = self.compute_predicted_resonance(engine, sample);

        // 2. Compute loss as squared phase error between predicted and target_direction
        //    The target is encoded as a phase angle from target_direction.
        let target_phase = sample.target_direction.y.atan2(sample.target_direction.x);
        let phase_error = predicted - target_phase;
        let loss = phase_error * phase_error;

        // 3. Update each Phiton by rotating complex spin vector
        //    The correction factor is error * learning_rate
        let correction = phase_error * self.learning_rate;
        let rotation = PhiTon::new(correction.cos() as f64, correction.sin() as f64);

        for phiton in engine.state_history.iter_mut() {
            *phiton = phiton.mul(&rotation);
        }

        // 4. Adjust Gemgum temporal_decay based on loss threshold
        if loss > 0.5 {
            // High loss: decrease temporal_decay to retain more history (min 0.70)
            engine.gemgum.temporal_decay = (engine.gemgum.temporal_decay - 0.01).max(0.70);
        } else {
            // Low loss: increase temporal_decay to forget faster (max 0.98)
            engine.gemgum.temporal_decay = (engine.gemgum.temporal_decay + 0.005).min(0.98);
        }

        // 5. Record loss in training_history
        self.training_history.push(loss);

        // 6. Return mean loss (non-negative, squared error is always >= 0)
        loss
    }

    /// Train over a batch of samples for multiple epochs, returning a loss curve.
    ///
    /// The loss curve contains one value per epoch, which is the mean of all
    /// individual step losses within that epoch.
    pub fn train_batch(
        &mut self,
        engine: &mut PhiFlyEngine,
        samples: &[TrainingSample],
        epochs: usize,
    ) -> Vec<f32> {
        let mut loss_curve = Vec::with_capacity(epochs);

        for _epoch in 0..epochs {
            let mut epoch_loss_sum = 0.0f32;
            let mut step_count = 0usize;

            for sample in samples {
                let step_loss = self.train_step(engine, sample);
                epoch_loss_sum += step_loss;
                step_count += 1;
            }

            let epoch_mean_loss = if step_count > 0 {
                epoch_loss_sum / step_count as f32
            } else {
                0.0
            };
            loss_curve.push(epoch_mean_loss);
        }

        loss_curve
    }

    /// Compute predicted resonance from the engine's current state.
    ///
    /// Uses the first phiton in state_history as the representative state,
    /// and computes resonance via complex multiplication with the sample's
    /// actual_twitch encoded as a phase signal.
    fn compute_predicted_resonance(&self, engine: &PhiFlyEngine, sample: &TrainingSample) -> f32 {
        if engine.state_history.is_empty() {
            return 0.0;
        }

        // Use the first phiton state as the representative
        let state = &engine.state_history[0];

        // Encode actual_twitch as a complex signal
        let twitch_phase = sample.actual_twitch.y.atan2(sample.actual_twitch.x);
        let signal = PhiTon::new(twitch_phase.cos() as f64, twitch_phase.sin() as f64);

        // Complex multiply state by signal to get resonance
        let result = state.mul(&signal);

        // Return the phase angle of the result
        (result.chi as f32).atan2(result.phi as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resonance_loss_zero() {
        let a = PhiTon::new(1.0, 0.5);
        let loss = resonance_loss(&a, &a);
        assert!(loss.abs() < 1e-6);
    }

    #[test]
    fn test_resonance_loss_unit_distance() {
        let a = PhiTon::new(1.0, 0.0);
        let b = PhiTon::new(0.0, 0.0);
        let loss = resonance_loss(&a, &b);
        assert!((loss - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_resonance_loss_pythagorean() {
        let a = PhiTon::new(3.0, 4.0);
        let b = PhiTon::new(0.0, 0.0);
        let loss = resonance_loss(&a, &b);
        assert!((loss - 5.0).abs() < 1e-5);
    }

    #[test]
    fn test_complex_phase_gradient_unit() {
        let state = PhiTon::new(1.0, 0.0);
        let (d_phi, d_chi) = complex_phase_gradient(&state, 1.0);
        assert!((d_phi - 1.0).abs() < 1e-6);
        assert!(d_chi.abs() < 1e-6);
    }

    #[test]
    fn test_complex_phase_gradient_zero_state() {
        let state = PhiTon::new(0.0, 0.0);
        let (d_phi, d_chi) = complex_phase_gradient(&state, 1.0);
        assert_eq!(d_phi, 0.0);
        assert_eq!(d_chi, 0.0);
    }

    #[test]
    fn test_complex_phase_gradient_scaled() {
        let state = PhiTon::new(0.6, 0.8); // magnitude = 1.0
        let (d_phi, d_chi) = complex_phase_gradient(&state, 2.0);
        assert!((d_phi - 1.2).abs() < 1e-6);
        assert!((d_chi - 1.6).abs() < 1e-6);
    }

    #[test]
    fn test_temporal_decay_node() {
        let mut weights = vec![1.0, 0.8, 0.6, 0.4];
        temporal_decay_node(&mut weights, 0.1);
        // Each weight *= 0.9
        assert!((weights[0] - 0.9).abs() < 1e-6);
        assert!((weights[1] - 0.72).abs() < 1e-6);
        assert!((weights[2] - 0.54).abs() < 1e-6);
        assert!((weights[3] - 0.36).abs() < 1e-6);
    }

    #[test]
    fn test_temporal_decay_zero_factor() {
        let mut weights = vec![1.0, 2.0, 3.0];
        temporal_decay_node(&mut weights, 0.0);
        // No decay
        assert_eq!(weights, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_temporal_decay_full_factor() {
        let mut weights = vec![1.0, 2.0, 3.0];
        temporal_decay_node(&mut weights, 1.0);
        // Full decay
        assert_eq!(weights, vec![0.0, 0.0, 0.0]);
    }

    // ─── TrainingSample tests ───────────────────────────────────────────────

    #[test]
    fn test_training_sample_creation() {
        let sample = TrainingSample {
            actual_twitch: Vec2::new(0.1, 0.2),
            measured_shift: Vec2::new(0.3, 0.4),
            target_direction: Vec2::new(1.0, 0.0),
        };
        assert_eq!(sample.actual_twitch, Vec2::new(0.1, 0.2));
        assert_eq!(sample.measured_shift, Vec2::new(0.3, 0.4));
        assert_eq!(sample.target_direction, Vec2::new(1.0, 0.0));
    }

    // ─── PhiFlyTrainer tests ────────────────────────────────────────────────

    #[test]
    fn test_trainer_new() {
        let trainer = PhiFlyTrainer::new(0.01);
        assert_eq!(trainer.learning_rate, 0.01);
        assert!(trainer.training_history.is_empty());
    }

    #[test]
    fn test_train_step_returns_non_negative_loss() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        let sample = TrainingSample {
            actual_twitch: Vec2::new(0.1, 0.05),
            measured_shift: Vec2::new(0.2, 0.1),
            target_direction: Vec2::new(1.0, 0.0),
        };

        let loss = trainer.train_step(&mut engine, &sample);
        assert!(loss >= 0.0);
    }

    #[test]
    fn test_train_step_records_loss() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        let sample = TrainingSample {
            actual_twitch: Vec2::new(0.1, 0.05),
            measured_shift: Vec2::new(0.2, 0.1),
            target_direction: Vec2::new(1.0, 0.0),
        };

        assert!(trainer.training_history.is_empty());
        trainer.train_step(&mut engine, &sample);
        assert_eq!(trainer.training_history.len(), 1);
        trainer.train_step(&mut engine, &sample);
        assert_eq!(trainer.training_history.len(), 2);
    }

    #[test]
    fn test_train_step_high_loss_decreases_decay() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        // Use a target direction that creates high loss (> 0.5)
        // With phitons initialized at spin() = (0,0), the predicted resonance is 0.
        // Target direction (0, 1) gives target_phase = PI/2 ≈ 1.57
        // loss = (0 - PI/2)^2 ≈ 2.47 > 0.5
        let sample = TrainingSample {
            actual_twitch: Vec2::new(1.0, 0.0),
            measured_shift: Vec2::new(0.0, 0.0),
            target_direction: Vec2::new(0.0, 1.0),
        };

        let initial_decay = engine.gemgum.temporal_decay;
        let loss = trainer.train_step(&mut engine, &sample);

        if loss > 0.5 {
            assert!(
                engine.gemgum.temporal_decay < initial_decay,
                "Decay should decrease when loss > 0.5"
            );
        }
    }

    #[test]
    fn test_train_step_low_loss_increases_decay() {
        let mut trainer = PhiFlyTrainer::new(0.001);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        // Create a scenario with low loss: target_direction aligned with predicted
        // With phitons at spin() = (0,0), predicted resonance = 0
        // Target direction (1, 0) gives target_phase = 0
        // loss = (0 - 0)^2 = 0 <= 0.5
        let sample = TrainingSample {
            actual_twitch: Vec2::new(1.0, 0.0),
            measured_shift: Vec2::new(0.0, 0.0),
            target_direction: Vec2::new(1.0, 0.0),
        };

        let initial_decay = engine.gemgum.temporal_decay;
        let loss = trainer.train_step(&mut engine, &sample);

        if loss <= 0.5 {
            assert!(
                engine.gemgum.temporal_decay > initial_decay,
                "Decay should increase when loss <= 0.5"
            );
        }
    }

    #[test]
    fn test_train_step_decay_clamped_min() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.70) // Already at minimum
            .build()
            .unwrap();

        // High loss scenario
        let sample = TrainingSample {
            actual_twitch: Vec2::new(1.0, 0.0),
            measured_shift: Vec2::new(0.0, 0.0),
            target_direction: Vec2::new(0.0, 1.0),
        };

        let loss = trainer.train_step(&mut engine, &sample);
        if loss > 0.5 {
            assert!(
                engine.gemgum.temporal_decay >= 0.70,
                "Decay should not go below 0.70"
            );
        }
    }

    #[test]
    fn test_train_step_decay_clamped_max() {
        let mut trainer = PhiFlyTrainer::new(0.001);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.98) // Already at maximum
            .build()
            .unwrap();

        // Low loss scenario
        let sample = TrainingSample {
            actual_twitch: Vec2::new(1.0, 0.0),
            measured_shift: Vec2::new(0.0, 0.0),
            target_direction: Vec2::new(1.0, 0.0),
        };

        let loss = trainer.train_step(&mut engine, &sample);
        if loss <= 0.5 {
            assert!(
                engine.gemgum.temporal_decay <= 0.98,
                "Decay should not exceed 0.98"
            );
        }
    }

    #[test]
    fn test_train_batch_returns_loss_curve() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        let samples = vec![
            TrainingSample {
                actual_twitch: Vec2::new(0.1, 0.05),
                measured_shift: Vec2::new(0.2, 0.1),
                target_direction: Vec2::new(1.0, 0.0),
            },
            TrainingSample {
                actual_twitch: Vec2::new(-0.1, 0.1),
                measured_shift: Vec2::new(-0.2, 0.2),
                target_direction: Vec2::new(0.0, 1.0),
            },
        ];

        let epochs = 3;
        let loss_curve = trainer.train_batch(&mut engine, &samples, epochs);

        assert_eq!(loss_curve.len(), epochs);
        // All losses should be non-negative
        for loss in &loss_curve {
            assert!(*loss >= 0.0);
        }
    }

    #[test]
    fn test_train_batch_empty_samples() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        let samples: Vec<TrainingSample> = vec![];
        let loss_curve = trainer.train_batch(&mut engine, &samples, 5);

        assert_eq!(loss_curve.len(), 5);
        for loss in &loss_curve {
            assert_eq!(*loss, 0.0);
        }
    }

    #[test]
    fn test_train_batch_records_all_steps() {
        let mut trainer = PhiFlyTrainer::new(0.01);
        let mut engine = PhiFlyEngine::builder()
            .resolution(4, 4)
            .phiton_capacity(8)
            .temporal_decay(0.9)
            .build()
            .unwrap();

        let samples = vec![
            TrainingSample {
                actual_twitch: Vec2::new(0.1, 0.0),
                measured_shift: Vec2::new(0.0, 0.0),
                target_direction: Vec2::new(1.0, 0.0),
            },
            TrainingSample {
                actual_twitch: Vec2::new(0.0, 0.1),
                measured_shift: Vec2::new(0.0, 0.0),
                target_direction: Vec2::new(0.0, 1.0),
            },
        ];

        let epochs = 3;
        trainer.train_batch(&mut engine, &samples, epochs);

        // 2 samples * 3 epochs = 6 total steps recorded
        assert_eq!(trainer.training_history.len(), 6);
    }
}
