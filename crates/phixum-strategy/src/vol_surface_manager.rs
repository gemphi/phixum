/// Maintains sparse implied-volatility points.
#[derive(Debug, Default, Clone)]
pub struct VolSurfaceManager {
    points: Vec<(f64, f64, f64)>,
}

impl VolSurfaceManager {
    /// Creates an empty surface manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an implied-volatility observation.
    pub fn set_point(&mut self, strike: f64, expiry_years: f64, iv: f64) {
        self.points.push((strike, expiry_years, iv));
    }

    /// Returns the nearest observed volatility for sparse fallback pricing.
    pub fn nearest_vol(&self, strike: f64, expiry_years: f64) -> Option<f64> {
        self.points
            .iter()
            .min_by(|left, right| {
                let left_distance = (left.0 - strike).abs() + (left.1 - expiry_years).abs();
                let right_distance = (right.0 - strike).abs() + (right.1 - expiry_years).abs();
                left_distance
                    .partial_cmp(&right_distance)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|point| point.2)
    }
}
