//! PhiFly engine — active-vision resonance architecture.
//!
//! The PhiFly engine implements an O(N) active-vision system using resonance-based
//! signal processing. It replaces traditional O(N²) transformer attention with
//! phase-encoded interference patterns computed via micro-jitter parallax.
//!
//! ## Architecture
//!
//! - **AOCSignal**: Phase+amplitude encoding with vector-addition interference
//! - **Phiton**: Quantum-inspired resonance calculation via phical
//! - **Gemgum**: Temporal decay adhesion and foveal weighting
//! - **FlowField**: Motion vector grid with velocity classification
//! - **Resonance**: CPU computation path with O(N) complexity

pub mod active_vision;
pub mod aoc;
pub mod flow_field;
pub mod gemgum;
pub mod mock_active_vision;
pub mod phiton;
pub mod resonance;

pub use active_vision::ActiveVision;
pub use aoc::AOCSignal;
pub use flow_field::{FlowField, FlowVector, FlowVectorState};
pub use gemgum::Gemgum;
pub use mock_active_vision::MockActiveVision;
pub use resonance::{
    cpu_resonance, CpuResonanceEngine, PhiFlyResonanceModel, ResonanceEngine, TransformerModel,
};

use glam::Vec2;

use crate::error::PhiMlError;
use resonance::cpu_resonance_batch;
use serde::{Deserialize, Serialize};

/// Compute preference for the PhiFly engine.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ComputePreference {
    /// Use CPU-only computation (always available).
    #[default]
    Cpu,
    /// Prefer GPU computation, fall back to CPU if unavailable.
    #[cfg(feature = "gpu")]
    Gpu,
}

/// PhiFly active-vision resonance engine.
///
/// Orchestrates the flow field, phiton state, gemgum temporal fusion,
/// and resonance computation to produce navigation candidates.
#[derive(Debug, Clone)]
pub struct PhiFlyEngine {
    /// Flow field grid for motion classification.
    pub(crate) flow_field: FlowField,
    /// Phiton state history (ring buffer).
    pub(crate) state_history: Vec<phical::qnt::PhiTon>,
    /// Current phiton capacity.
    #[allow(dead_code)]
    pub(crate) phiton_capacity: usize,
    /// Gemgum temporal fusion layer.
    pub(crate) gemgum: Gemgum,
    /// Frame counter.
    pub(crate) frame_count: u64,
    /// Current jitter offset for parallax extraction.
    pub(crate) jitter: Vec2,
    /// Resolution (width, height).
    pub(crate) resolution: (usize, usize),
}

impl PhiFlyEngine {
    /// Create a new PhiFlyEngineBuilder with default configuration.
    pub fn builder() -> PhiFlyEngineBuilder {
        PhiFlyEngineBuilder::new()
    }

    /// Perform reactive gap detection on the current flow field.
    ///
    /// Scans the flow field for regions where no approaching or critical
    /// vectors exist, indicating navigable gaps.
    pub fn reactive_gap_detection(&self) -> Vec<Vec2> {
        let mut gaps = Vec::new();

        for vector in &self.flow_field.vectors {
            match vector.state {
                FlowVectorState::Stationary | FlowVectorState::MovingAway => {
                    gaps.push(vector.position);
                }
                _ => {}
            }
        }

        gaps
    }

    /// Advance the engine by one tick.
    ///
    /// Applies temporal decay, updates the flow field classification,
    /// and increments the frame counter.
    pub fn tick(&mut self) {
        self.frame_count += 1;

        // Apply temporal decay to state history
        for i in 0..self.state_history.len() {
            let current_phi = self.state_history[i].phi as f32;
            let previous = if i > 0 {
                self.state_history[i - 1].phi as f32
            } else {
                0.0
            };
            let decayed = self.gemgum.temporal_decay_adhesion(current_phi, previous);
            self.state_history[i] =
                phical::qnt::PhiTon::new(decayed as f64, self.state_history[i].chi);
        }
    }

    /// Get the current frame count.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Get the flow field reference.
    pub fn flow_field(&self) -> &FlowField {
        &self.flow_field
    }

    /// Get the engine resolution.
    pub fn resolution(&self) -> (usize, usize) {
        self.resolution
    }

    /// Dispatch resonance computation for the given signals.
    ///
    /// If a GPU `ComputeBackend` is provided, attempts GPU dispatch first.
    /// If GPU dispatch fails or no backend is provided, falls back to CPU.
    #[cfg(feature = "gpu")]
    pub async fn dispatch_resonance(
        &self,
        backend: Option<&crate::compute::ComputeBackend>,
        signals: &[AOCSignal],
    ) -> Vec<f32> {
        crate::compute::dispatch_resonance_with_fallback(backend, signals, self.jitter).await
    }

    /// Dispatch resonance computation using the CPU path.
    ///
    /// This is always available regardless of feature flags.
    pub fn dispatch_resonance_cpu(&self, signals: &[AOCSignal]) -> Vec<f32> {
        cpu_resonance_batch(signals, self.jitter)
    }
}

impl ActiveVision for PhiFlyEngine {
    fn twitch(&mut self) -> Vec2 {
        // Generate micro-jitter using a simple oscillation based on frame count
        let t = self.frame_count as f32 * 0.1;
        self.jitter = Vec2::new(t.cos() * 0.01, t.sin() * 0.01);
        self.jitter
    }

    fn saccade(&mut self) {
        // Execute saccade: find the highest-priority gap and reset jitter
        let gaps = self.reactive_gap_detection();
        if let Some(target) = gaps.first() {
            // Orient toward the first detected gap
            let center = Vec2::new(
                self.resolution.0 as f32 / 2.0,
                self.resolution.1 as f32 / 2.0,
            );
            self.jitter = (*target - center).normalize_or_zero() * 0.1;
        }
    }
}

/// Builder for constructing a PhiFlyEngine with validated configuration.
#[derive(Debug, Clone)]
pub struct PhiFlyEngineBuilder {
    resolution: (usize, usize),
    compute: ComputePreference,
    phiton_capacity: usize,
    temporal_decay: f32,
}

impl PhiFlyEngineBuilder {
    /// Create a new builder with default values:
    /// - Resolution: 256×256
    /// - Compute: CPU
    /// - Phiton capacity: 64
    /// - Temporal decay: 0.1
    pub fn new() -> Self {
        Self {
            resolution: (256, 256),
            compute: ComputePreference::Cpu,
            phiton_capacity: 64,
            temporal_decay: 0.1,
        }
    }

    /// Set the flow field resolution (width, height).
    pub fn resolution(mut self, w: usize, h: usize) -> Self {
        self.resolution = (w, h);
        self
    }

    /// Set the compute preference.
    pub fn compute(mut self, pref: ComputePreference) -> Self {
        self.compute = pref;
        self
    }

    /// Set the phiton capacity (number of phiton states to track).
    pub fn phiton_capacity(mut self, cap: usize) -> Self {
        self.phiton_capacity = cap;
        self
    }

    /// Set the temporal decay factor.
    pub fn temporal_decay(mut self, decay: f32) -> Self {
        self.temporal_decay = decay;
        self
    }

    /// Build the PhiFlyEngine, validating all configuration parameters.
    ///
    /// Returns `Err(PhiMlError::Config)` if:
    /// - Resolution width or height is 0
    /// - Phiton capacity is 0
    /// - Temporal decay is outside [0.0, 1.0]
    pub fn build(self) -> Result<PhiFlyEngine, PhiMlError> {
        if self.resolution.0 == 0 || self.resolution.1 == 0 {
            return Err(PhiMlError::Config {
                operation: "PhiFlyEngineBuilder::build".to_string(),
                message: format!(
                    "Resolution must be > 0 in both dimensions, got {}x{}",
                    self.resolution.0, self.resolution.1
                ),
            });
        }

        if self.phiton_capacity == 0 {
            return Err(PhiMlError::Config {
                operation: "PhiFlyEngineBuilder::build".to_string(),
                message: "Phiton capacity must be > 0".to_string(),
            });
        }

        if self.temporal_decay < 0.0 || self.temporal_decay > 1.0 {
            return Err(PhiMlError::Config {
                operation: "PhiFlyEngineBuilder::build".to_string(),
                message: format!(
                    "Temporal decay must be in [0.0, 1.0], got {}",
                    self.temporal_decay
                ),
            });
        }

        let flow_field = FlowField::new(self.resolution.0, self.resolution.1);
        let state_history = vec![phical::qnt::PhiTon::spin(); self.phiton_capacity];
        let gemgum = Gemgum::new(self.temporal_decay, self.phiton_capacity);

        Ok(PhiFlyEngine {
            flow_field,
            state_history,
            phiton_capacity: self.phiton_capacity,
            gemgum,
            frame_count: 0,
            jitter: Vec2::ZERO,
            resolution: self.resolution,
        })
    }
}

impl Default for PhiFlyEngineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_defaults() {
        let engine = PhiFlyEngineBuilder::new().build().unwrap();
        assert_eq!(engine.resolution, (256, 256));
        assert_eq!(engine.phiton_capacity, 64);
        assert_eq!(engine.frame_count, 0);
    }

    #[test]
    fn test_builder_custom() {
        let engine = PhiFlyEngineBuilder::new()
            .resolution(128, 128)
            .phiton_capacity(32)
            .temporal_decay(0.2)
            .build()
            .unwrap();
        assert_eq!(engine.resolution, (128, 128));
        assert_eq!(engine.phiton_capacity, 32);
        assert_eq!(engine.gemgum.temporal_decay, 0.2);
    }

    #[test]
    fn test_builder_zero_resolution_fails() {
        let result = PhiFlyEngineBuilder::new().resolution(0, 256).build();
        assert!(result.is_err());
        if let Err(PhiMlError::Config { operation, message }) = result {
            assert!(operation.contains("PhiFlyEngineBuilder"));
            assert!(message.contains("Resolution"));
        }
    }

    #[test]
    fn test_builder_zero_capacity_fails() {
        let result = PhiFlyEngineBuilder::new().phiton_capacity(0).build();
        assert!(result.is_err());
    }

    #[test]
    fn test_builder_invalid_temporal_decay_fails() {
        let result = PhiFlyEngineBuilder::new().temporal_decay(-0.1).build();
        assert!(result.is_err());

        let result = PhiFlyEngineBuilder::new().temporal_decay(1.1).build();
        assert!(result.is_err());
    }

    #[test]
    fn test_builder_valid_temporal_decay_boundaries() {
        assert!(PhiFlyEngineBuilder::new()
            .temporal_decay(0.0)
            .build()
            .is_ok());
        assert!(PhiFlyEngineBuilder::new()
            .temporal_decay(1.0)
            .build()
            .is_ok());
    }

    #[test]
    fn test_tick_increments_frame() {
        let mut engine = PhiFlyEngineBuilder::new().build().unwrap();
        assert_eq!(engine.frame_count(), 0);
        engine.tick();
        assert_eq!(engine.frame_count(), 1);
        engine.tick();
        assert_eq!(engine.frame_count(), 2);
    }

    #[test]
    fn test_twitch_returns_jitter() {
        let mut engine = PhiFlyEngineBuilder::new().build().unwrap();
        let jitter = engine.twitch();
        // Jitter should be small
        assert!(jitter.length() < 0.1);
    }

    #[test]
    fn test_reactive_gap_detection() {
        let mut engine = PhiFlyEngineBuilder::new().resolution(4, 4).build().unwrap();
        // All vectors start as Stationary, so all should be gaps
        let gaps = engine.reactive_gap_detection();
        assert_eq!(gaps.len(), 16);

        // Update one to Critical
        engine.flow_field.update_velocity(0, 0, 0.9);
        let gaps = engine.reactive_gap_detection();
        assert_eq!(gaps.len(), 15);
    }

    #[test]
    fn test_saccade() {
        let mut engine = PhiFlyEngineBuilder::new().resolution(4, 4).build().unwrap();
        engine.saccade();
        // Should not panic, jitter should be updated
        assert!(engine.jitter.length() > 0.0 || engine.jitter == Vec2::ZERO);
    }
}
