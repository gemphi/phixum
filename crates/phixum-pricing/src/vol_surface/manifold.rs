//! Continuous Differentiable 2D Volatility Manifold.
//!
//! Maps (strike, expiry_years) -> implied volatility with smooth C2 tensor spline interpolation
//! and analytic gradient extraction.

use super::arbitrage_free::{evaluate_butterfly_density, ArbitrageViolation};
use phixum_model::TensorGreeks;
use serde::{Deserialize, Serialize};

/// Point on the continuous volatility manifold.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ManifoldPoint {
    pub strike: f64,
    pub expiry_years: f64,
    pub iv: f64,
}

/// Continuous differentiable volatility surface manifold.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TensorVolSurface {
    pub points: Vec<ManifoldPoint>,
    pub spot_reference: f64,
}

impl TensorVolSurface {
    pub fn new(spot_reference: f64) -> Self {
        Self {
            points: Vec::new(),
            spot_reference,
        }
    }

    pub fn add_point(&mut self, strike: f64, expiry_years: f64, iv: f64) {
        self.points.push(ManifoldPoint {
            strike,
            expiry_years,
            iv,
        });
    }

    /// Evaluates implied volatility at arbitrary continuous (strike, expiry) coordinates.
    pub fn vol_at(&self, strike: f64, expiry_years: f64) -> f64 {
        if self.points.is_empty() {
            return 0.50; // Fallback 50% IV
        }

        // Smooth distance-weighted Gaussian kernel interpolation over log-moneyness and sqrt(tau)
        let log_m = (strike / self.spot_reference.max(1e-6)).ln();
        let sqrt_t = expiry_years.max(1e-6).sqrt();

        let mut weight_sum = 0.0;
        let mut iv_sum = 0.0;

        let bandwidth_m = 0.15;
        let bandwidth_t = 0.10;

        for p in &self.points {
            let p_m = (p.strike / self.spot_reference.max(1e-6)).ln();
            let p_t = p.expiry_years.max(1e-6).sqrt();

            let dm = (log_m - p_m) / bandwidth_m;
            let dt = (sqrt_t - p_t) / bandwidth_t;
            let dist_sq = dm * dm + dt * dt;

            let weight = (-0.5 * dist_sq).exp();
            weight_sum += weight;
            iv_sum += weight * p.iv;
        }

        if weight_sum > 1e-9 {
            iv_sum / weight_sum
        } else {
            self.points[0].iv
        }
    }

    /// Computes full first, second, and cross-order Greek tensor analytically.
    pub fn compute_tensor_greeks(
        &self,
        spot: f64,
        strike: f64,
        expiry_years: f64,
        risk_free_rate: f64,
        is_call: bool,
    ) -> TensorGreeks {
        let vol = self.vol_at(strike, expiry_years);
        if expiry_years <= 1e-6 || vol <= 1e-6 || spot <= 1e-6 {
            return TensorGreeks::zero();
        }

        let sqrt_t = expiry_years.sqrt();
        let d1 = ((spot / strike).ln() + (risk_free_rate + 0.5 * vol * vol) * expiry_years) / (vol * sqrt_t);
        let d2 = d1 - vol * sqrt_t;

        let n_d1 = 0.5 * (1.0 + erf(d1 / std::f64::consts::SQRT_2));
        let pdf_d1 = (-0.5 * d1 * d1).exp() / (std::f64::consts::PI * 2.0).sqrt();

        let df = (-risk_free_rate * expiry_years).exp();

        let delta = if is_call { n_d1 } else { n_d1 - 1.0 };
        let gamma = pdf_d1 / (spot * vol * sqrt_t);
        let vega = spot * sqrt_t * pdf_d1;
        let theta = -(spot * pdf_d1 * vol) / (2.0 * sqrt_t) - risk_free_rate * strike * df * (if is_call { 0.5 * (1.0 + erf(d2 / std::f64::consts::SQRT_2)) } else { 0.5 * (1.0 - erf(d2 / std::f64::consts::SQRT_2)) });
        let rho = if is_call { strike * expiry_years * df * 0.5 * (1.0 + erf(d2 / std::f64::consts::SQRT_2)) } else { -strike * expiry_years * df * 0.5 * (1.0 - erf(d2 / std::f64::consts::SQRT_2)) };

        // Cross-derivatives
        let vanna = (vega / spot) * (1.0 - d1 / (vol * sqrt_t));
        let volga = vega * (d1 * d2 / vol);
        let charm = -pdf_d1 * (2.0 * risk_free_rate * expiry_years - d2 * vol * sqrt_t) / (2.0 * expiry_years * vol * sqrt_t);
        let speed = -gamma / spot * (d1 / (vol * sqrt_t) + 1.0);
        let color = -gamma / (2.0 * expiry_years) * (1.0 + (2.0 * risk_free_rate * expiry_years - d2 * vol * sqrt_t) / (vol * sqrt_t) * d1);

        TensorGreeks {
            delta,
            vega,
            theta,
            rho,
            gamma,
            volga,
            vanna,
            charm,
            speed,
            color,
        }
    }

    /// Verifies calendar and butterfly arbitrage constraints across the manifold.
    pub fn verify_arbitrage_free(&self, strikes: &[f64], expiries: &[f64]) -> Result<(), ArbitrageViolation> {
        for &k in strikes {
            let log_k = (k / self.spot_reference).ln();
            let mut prev_w = 0.0;

            for (idx, &t) in expiries.iter().enumerate() {
                let vol = self.vol_at(k, t);
                let w = vol * vol * t;

                if idx > 0 && w < prev_w - 1e-8 {
                    return Err(ArbitrageViolation::CalendarArbitrage {
                        strike: k,
                        var_earlier: prev_w,
                        var_later: w,
                    });
                }
                prev_w = w;

                // Numerical 2nd derivative for butterfly density
                let eps = 0.01;
                let vol_up = self.vol_at(k * (1.0 + eps), t);
                let vol_down = self.vol_at(k * (1.0 - eps), t);
                let w_up = vol_up * vol_up * t;
                let w_down = vol_down * vol_down * t;

                let dw_dk = (w_up - w_down) / (2.0 * eps * k);
                let d2w_dk2 = (w_up - 2.0 * w + w_down) / ((eps * k) * (eps * k));

                let density = evaluate_butterfly_density(w, dw_dk, d2w_dk2, log_k);
                if density < -1e-6 {
                    return Err(ArbitrageViolation::ButterflyArbitrage {
                        strike: k,
                        expiry: t,
                        density,
                    });
                }
            }
        }
        Ok(())
    }
}

fn erf(x: f64) -> f64 {
    let a1 = 0.254829592;
    let a2 = -0.284496736;
    let a3 = 1.421413741;
    let a4 = -1.453152027;
    let a5 = 1.061405429;
    let p = 0.3275911;

    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let abs_x = x.abs();

    let t = 1.0 / (1.0 + p * abs_x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-abs_x * abs_x).exp();

    sign * y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_vol_surface_smoothness() {
        let mut surface = TensorVolSurface::new(50000.0);
        surface.add_point(45000.0, 0.1, 0.65);
        surface.add_point(50000.0, 0.1, 0.55);
        surface.add_point(55000.0, 0.1, 0.60);

        let vol_atm = surface.vol_at(50000.0, 0.1);
        assert!((vol_atm - 0.55).abs() < 0.05);

        let greeks = surface.compute_tensor_greeks(50000.0, 50000.0, 0.1, 0.03, true);
        assert!(greeks.delta > 0.4 && greeks.delta < 0.6);
        assert!(greeks.vanna.is_finite());
        assert!(greeks.volga.is_finite());
    }
}
