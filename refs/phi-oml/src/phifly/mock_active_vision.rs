//! MockActiveVision — deterministic test helper for the ActiveVision trait.
//!
//! Produces a predictable cos/sin wave jitter pattern scaled by a configurable
//! amplitude, useful for testing PhiFly integration without real sensor input.

use glam::Vec2;

use super::ActiveVision;

/// Deterministic test implementation of [`ActiveVision`] producing wave-like jitter.
///
/// Each call to [`twitch()`](ActiveVision::twitch) returns a cosine/sine vector
/// scaled by `jitter_amplitude`, advancing an internal step counter. Calling
/// [`saccade()`](ActiveVision::saccade) resets the counter to zero.
#[derive(Debug, Clone)]
pub struct MockActiveVision {
    /// Amplitude scaling factor for the jitter wave.
    pub jitter_amplitude: f32,
    /// Number of twitch steps since construction or last saccade.
    pub step_count: u32,
    /// The most recently returned twitch vector.
    pub last_twitch: Vec2,
}

impl MockActiveVision {
    /// Create a new `MockActiveVision` with the given jitter amplitude.
    ///
    /// Initializes `step_count` to 0 and `last_twitch` to `Vec2::ZERO`.
    pub fn new(jitter_amplitude: f32) -> Self {
        Self {
            jitter_amplitude,
            step_count: 0,
            last_twitch: Vec2::ZERO,
        }
    }
}

impl ActiveVision for MockActiveVision {
    fn twitch(&mut self) -> Vec2 {
        let t = self.step_count as f32 * 0.2;
        let jitter = Vec2::new(t.cos(), t.sin()) * self.jitter_amplitude;
        self.step_count += 1;
        self.last_twitch = jitter;
        jitter
    }

    fn saccade(&mut self) {
        self.step_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_initializes_correctly() {
        let mock = MockActiveVision::new(0.5);
        assert_eq!(mock.jitter_amplitude, 0.5);
        assert_eq!(mock.step_count, 0);
        assert_eq!(mock.last_twitch, Vec2::ZERO);
    }

    #[test]
    fn test_twitch_returns_cos_sin_wave() {
        let mut mock = MockActiveVision::new(1.0);

        // First twitch: t = 0 * 0.2 = 0.0 → cos(0)=1, sin(0)=0
        let v0 = mock.twitch();
        assert!((v0.x - 1.0).abs() < 1e-6);
        assert!((v0.y - 0.0).abs() < 1e-6);
        assert_eq!(mock.step_count, 1);

        // Second twitch: t = 1 * 0.2 = 0.2 → cos(0.2), sin(0.2)
        let v1 = mock.twitch();
        assert!((v1.x - 0.2_f32.cos()).abs() < 1e-6);
        assert!((v1.y - 0.2_f32.sin()).abs() < 1e-6);
        assert_eq!(mock.step_count, 2);
    }

    #[test]
    fn test_twitch_scales_by_amplitude() {
        let mut mock = MockActiveVision::new(2.5);
        let v = mock.twitch();
        // t=0: cos(0)*2.5=2.5, sin(0)*2.5=0.0
        assert!((v.x - 2.5).abs() < 1e-6);
        assert!((v.y - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_saccade_resets_step_count() {
        let mut mock = MockActiveVision::new(1.0);
        mock.twitch();
        mock.twitch();
        mock.twitch();
        assert_eq!(mock.step_count, 3);

        mock.saccade();
        assert_eq!(mock.step_count, 0);
    }

    #[test]
    fn test_twitch_after_saccade_restarts_wave() {
        let mut mock = MockActiveVision::new(1.0);
        mock.twitch(); // step 0
        mock.twitch(); // step 1
        mock.saccade();

        // After saccade, next twitch should be at step 0 again
        let v = mock.twitch();
        assert!((v.x - 1.0).abs() < 1e-6);
        assert!((v.y - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_last_twitch_stores_most_recent() {
        let mut mock = MockActiveVision::new(1.0);
        let v0 = mock.twitch();
        assert_eq!(mock.last_twitch, v0);

        let v1 = mock.twitch();
        assert_eq!(mock.last_twitch, v1);
    }
}
