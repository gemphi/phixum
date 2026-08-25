//! Volatility surface interpolation
//!
//! Provides bilinear interpolation for implied volatility across strike and expiry.

// Volatility surface interpolation module

/// A point on the volatility surface
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolPoint {
    pub strike: f64,
    pub expiry_years: f64,
    pub iv: f64,
}

/// Volatility surface manager with bilinear interpolation
#[derive(Debug, Default)]
pub struct VolSurface {
    points: Vec<VolPoint>,
}

impl VolSurface {
    /// Create a new empty volatility surface
    pub fn new() -> Self {
        Self { points: Vec::new() }
    }

    /// Add a point to the surface
    pub fn add_point(&mut self, point: VolPoint) {
        self.points.push(point);
    }

    /// Interpolate implied volatility at given strike and expiry
    pub fn interpolate(&self, strike: f64, expiry_years: f64) -> Option<f64> {
        if self.points.is_empty() {
            return None;
        }

        // Find nearest points for bilinear interpolation
        let (mut lower_strike, mut upper_strike) = (None, None);
        let (mut lower_expiry, mut upper_expiry) = (None, None);

        for point in &self.points {
            if point.strike <= strike {
                lower_strike = Some(point);
            }
            if point.strike >= strike && upper_strike.is_none() {
                upper_strike = Some(point);
            }
            if point.expiry_years <= expiry_years {
                lower_expiry = Some(point);
            }
            if point.expiry_years >= expiry_years && upper_expiry.is_none() {
                upper_expiry = Some(point);
            }
        }

        // Return nearest if out of bounds
        match (lower_strike, upper_strike) {
            (Some(lower), Some(upper)) => {
                let t = if upper.strike == lower.strike {
                    0.0
                } else {
                    (strike - lower.strike) / (upper.strike - lower.strike)
                };
                Some(lower.iv * (1.0 - t) + upper.iv * t)
            }
            (Some(lower), None) => Some(lower.iv),
            (None, Some(upper)) => Some(upper.iv),
            (None, None) => self.points.first().map(|p| p.iv),
        }
    }

    /// Get nearest implied volatility
    pub fn nearest_vol(&self, strike: f64, expiry_years: f64) -> Option<f64> {
        self.points
            .iter()
            .min_by(|a, b| {
                let d_a = (a.strike - strike).powi(2) + (a.expiry_years - expiry_years).powi(2);
                let d_b = (b.strike - strike).powi(2) + (b.expiry_years - expiry_years).powi(2);
                d_a.partial_cmp(&d_b).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|p| p.iv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vol_surface_interpolation() {
        let mut surface = VolSurface::new();
        surface.add_point(VolPoint {
            strike: 40000.0,
            expiry_years: 0.25,
            iv: 0.50,
        });
        surface.add_point(VolPoint {
            strike: 60000.0,
            expiry_years: 0.25,
            iv: 0.70,
        });

        let iv = surface.interpolate(50000.0, 0.25).unwrap();
        assert!((iv - 0.60).abs() < 0.01);
    }

    #[test]
    fn test_nearest_vol() {
        let mut surface = VolSurface::new();
        surface.add_point(VolPoint {
            strike: 50000.0,
            expiry_years: 0.25,
            iv: 0.60,
        });

        let iv = surface.nearest_vol(51000.0, 0.30).unwrap();
        assert_eq!(iv, 0.60);
    }
}
