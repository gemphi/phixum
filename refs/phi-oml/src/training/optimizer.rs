//! Optimizer implementations for the portable training graph.
//!
//! Provides SGD (with momentum), Adam, AdamW, and RMSProp optimizers that update
//! parameter tensors given their computed gradients.

use crate::error::PhiMlError;
use crate::training::tensor::{check_nan_inf, Tensor};

/// Optimizer variants for training.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Optimizer {
    /// Stochastic Gradient Descent with optional momentum.
    Sgd {
        /// Learning rate.
        lr: f32,
        /// Momentum factor in [0.0, 1.0].
        momentum: f32,
        /// Velocity buffers (one per parameter tensor).
        velocity: Vec<Vec<f32>>,
    },
    /// Adam optimizer with bias correction.
    Adam {
        /// Learning rate.
        lr: f32,
        /// Exponential decay rate for first moment estimates.
        beta1: f32,
        /// Exponential decay rate for second moment estimates.
        beta2: f32,
        /// Small constant for numerical stability.
        epsilon: f32,
        /// First moment estimates (one per parameter tensor).
        m: Vec<Vec<f32>>,
        /// Second moment estimates (one per parameter tensor).
        v: Vec<Vec<f32>>,
        /// Time step counter.
        t: usize,
    },
    /// AdamW optimizer (Adam with decoupled weight decay).
    AdamW {
        /// Learning rate.
        lr: f32,
        /// Exponential decay rate for first moment estimates.
        beta1: f32,
        /// Exponential decay rate for second moment estimates.
        beta2: f32,
        /// Small constant for numerical stability.
        epsilon: f32,
        /// Weight decay coefficient.
        weight_decay: f32,
        /// First moment estimates (one per parameter tensor).
        m: Vec<Vec<f32>>,
        /// Second moment estimates (one per parameter tensor).
        v: Vec<Vec<f32>>,
        /// Time step counter.
        t: usize,
    },
    /// RMSProp optimizer with optional momentum.
    ///
    /// Maintains a running average of squared gradients and divides the gradient
    /// by the root of this average to normalize the update magnitude.
    RmsProp {
        /// Learning rate.
        lr: f32,
        /// Decay rate for the running average of squared gradients (default 0.99).
        alpha: f32,
        /// Small constant for numerical stability (default 1e-8).
        epsilon: f32,
        /// Momentum factor (default 0.0). When > 0, uses momentum-based updates.
        momentum: f32,
        /// Running average of squared gradients (one per parameter tensor).
        running_avg: Vec<Vec<f32>>,
        /// Velocity buffers for momentum (one per parameter tensor).
        velocity: Vec<Vec<f32>>,
    },
}

impl Optimizer {
    /// Create a new SGD optimizer.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if momentum is not in [0.0, 1.0].
    pub fn sgd(lr: f32, momentum: f32) -> Result<Self, PhiMlError> {
        if !(0.0..=1.0).contains(&momentum) {
            return Err(PhiMlError::Config {
                operation: "Optimizer::sgd".to_string(),
                message: format!("Momentum must be in [0.0, 1.0], got {}", momentum),
            });
        }
        Ok(Optimizer::Sgd {
            lr,
            momentum,
            velocity: Vec::new(),
        })
    }

    /// Create a new Adam optimizer.
    pub fn adam(lr: f32, beta1: f32, beta2: f32, epsilon: f32) -> Self {
        Optimizer::Adam {
            lr,
            beta1,
            beta2,
            epsilon,
            m: Vec::new(),
            v: Vec::new(),
            t: 0,
        }
    }

    /// Create a new AdamW optimizer.
    pub fn adamw(lr: f32, beta1: f32, beta2: f32, epsilon: f32, weight_decay: f32) -> Self {
        Optimizer::AdamW {
            lr,
            beta1,
            beta2,
            epsilon,
            weight_decay,
            m: Vec::new(),
            v: Vec::new(),
            t: 0,
        }
    }

    /// Create a new RMSProp optimizer.
    ///
    /// # Arguments
    /// * `lr` - Learning rate
    /// * `alpha` - Decay rate for running average of squared gradients (default 0.99)
    /// * `epsilon` - Small constant for numerical stability (default 1e-8)
    /// * `momentum` - Momentum factor (default 0.0)
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if:
    /// - `alpha` is not in (0.0, 1.0]
    /// - `momentum` is not in [0.0, 1.0]
    /// - `epsilon` is not positive
    pub fn rmsprop(lr: f32, alpha: f32, epsilon: f32, momentum: f32) -> Result<Self, PhiMlError> {
        if alpha <= 0.0 || alpha > 1.0 {
            return Err(PhiMlError::Config {
                operation: "Optimizer::rmsprop".to_string(),
                message: format!("alpha must be in (0.0, 1.0], got {}", alpha),
            });
        }
        if !(0.0..=1.0).contains(&momentum) {
            return Err(PhiMlError::Config {
                operation: "Optimizer::rmsprop".to_string(),
                message: format!("momentum must be in [0.0, 1.0], got {}", momentum),
            });
        }
        if epsilon <= 0.0 {
            return Err(PhiMlError::Config {
                operation: "Optimizer::rmsprop".to_string(),
                message: format!("epsilon must be positive, got {}", epsilon),
            });
        }
        Ok(Optimizer::RmsProp {
            lr,
            alpha,
            epsilon,
            momentum,
            running_avg: Vec::new(),
            velocity: Vec::new(),
        })
    }

    /// Perform one optimization step, updating parameters using gradients.
    ///
    /// `params` and `grads` must have the same length, and each pair must
    /// have matching shapes.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if shapes don't match or NaN/Inf is produced.
    pub fn step(&mut self, params: &mut [Tensor], grads: &[Tensor]) -> Result<(), PhiMlError> {
        if params.len() != grads.len() {
            return Err(PhiMlError::Runtime {
                operation: "Optimizer::step".to_string(),
                cause: format!(
                    "params length {} != grads length {}",
                    params.len(),
                    grads.len()
                ),
            });
        }

        match self {
            Optimizer::Sgd {
                lr,
                momentum,
                velocity,
            } => {
                // Initialize velocity buffers if needed
                if velocity.is_empty() {
                    *velocity = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                }

                for (i, (param, grad)) in params.iter_mut().zip(grads.iter()).enumerate() {
                    if param.shape() != grad.shape() {
                        return Err(PhiMlError::Runtime {
                            operation: "SGD::step".to_string(),
                            cause: format!(
                                "Param shape {:?} != grad shape {:?}",
                                param.shape(),
                                grad.shape()
                            ),
                        });
                    }

                    let vel = &mut velocity[i];
                    let param_data = param.data_mut();

                    for (j, (p, g)) in param_data.iter_mut().zip(grad.data().iter()).enumerate() {
                        vel[j] = *momentum * vel[j] + *g;
                        *p -= *lr * vel[j];
                    }

                    check_nan_inf(param.data(), "SGD::step")?;
                }
            }
            Optimizer::Adam {
                lr,
                beta1,
                beta2,
                epsilon,
                m,
                v,
                t,
            } => {
                *t += 1;

                // Initialize moment buffers if needed
                if m.is_empty() {
                    *m = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                    *v = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                }

                let bias_correction1 = 1.0 - beta1.powi(*t as i32);
                let bias_correction2 = 1.0 - beta2.powi(*t as i32);

                for (i, (param, grad)) in params.iter_mut().zip(grads.iter()).enumerate() {
                    if param.shape() != grad.shape() {
                        return Err(PhiMlError::Runtime {
                            operation: "Adam::step".to_string(),
                            cause: format!(
                                "Param shape {:?} != grad shape {:?}",
                                param.shape(),
                                grad.shape()
                            ),
                        });
                    }

                    let m_buf = &mut m[i];
                    let v_buf = &mut v[i];
                    let param_data = param.data_mut();

                    for (j, (p, g)) in param_data.iter_mut().zip(grad.data().iter()).enumerate() {
                        // Update biased first moment estimate
                        m_buf[j] = *beta1 * m_buf[j] + (1.0 - *beta1) * g;
                        // Update biased second moment estimate
                        v_buf[j] = *beta2 * v_buf[j] + (1.0 - *beta2) * g * g;

                        // Bias-corrected estimates
                        let m_hat = m_buf[j] / bias_correction1;
                        let v_hat = v_buf[j] / bias_correction2;

                        // Update parameter
                        *p -= *lr * m_hat / (v_hat.sqrt() + *epsilon);
                    }

                    check_nan_inf(param.data(), "Adam::step")?;
                }
            }
            Optimizer::AdamW {
                lr,
                beta1,
                beta2,
                epsilon,
                weight_decay,
                m,
                v,
                t,
            } => {
                *t += 1;

                // Initialize moment buffers if needed
                if m.is_empty() {
                    *m = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                    *v = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                }

                let bias_correction1 = 1.0 - beta1.powi(*t as i32);
                let bias_correction2 = 1.0 - beta2.powi(*t as i32);

                for (i, (param, grad)) in params.iter_mut().zip(grads.iter()).enumerate() {
                    if param.shape() != grad.shape() {
                        return Err(PhiMlError::Runtime {
                            operation: "AdamW::step".to_string(),
                            cause: format!(
                                "Param shape {:?} != grad shape {:?}",
                                param.shape(),
                                grad.shape()
                            ),
                        });
                    }

                    let m_buf = &mut m[i];
                    let v_buf = &mut v[i];
                    let param_data = param.data_mut();

                    for (j, (p, g)) in param_data.iter_mut().zip(grad.data().iter()).enumerate() {
                        // Apply weight decay (decoupled from gradient)
                        *p -= *lr * *weight_decay * *p;

                        // Update biased first moment estimate
                        m_buf[j] = *beta1 * m_buf[j] + (1.0 - *beta1) * g;
                        // Update biased second moment estimate
                        v_buf[j] = *beta2 * v_buf[j] + (1.0 - *beta2) * g * g;

                        // Bias-corrected estimates
                        let m_hat = m_buf[j] / bias_correction1;
                        let v_hat = v_buf[j] / bias_correction2;

                        // Update parameter
                        *p -= *lr * m_hat / (v_hat.sqrt() + *epsilon);
                    }

                    check_nan_inf(param.data(), "AdamW::step")?;
                }
            }
            Optimizer::RmsProp {
                lr,
                alpha,
                epsilon,
                momentum,
                running_avg,
                velocity,
            } => {
                // Initialize buffers if needed
                if running_avg.is_empty() {
                    *running_avg = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                    *velocity = params.iter().map(|p| vec![0.0; p.numel()]).collect();
                }

                for (i, (param, grad)) in params.iter_mut().zip(grads.iter()).enumerate() {
                    if param.shape() != grad.shape() {
                        return Err(PhiMlError::Runtime {
                            operation: "RmsProp::step".to_string(),
                            cause: format!(
                                "Param shape {:?} != grad shape {:?}",
                                param.shape(),
                                grad.shape()
                            ),
                        });
                    }

                    let avg_buf = &mut running_avg[i];
                    let vel_buf = &mut velocity[i];
                    let param_data = param.data_mut();

                    for (j, (p, g)) in param_data.iter_mut().zip(grad.data().iter()).enumerate() {
                        // Update running average of squared gradients
                        avg_buf[j] = *alpha * avg_buf[j] + (1.0 - *alpha) * g * g;

                        if *momentum > 0.0 {
                            // Momentum-based update
                            vel_buf[j] =
                                *momentum * vel_buf[j] + g / (avg_buf[j] + *epsilon).sqrt();
                            *p -= *lr * vel_buf[j];
                        } else {
                            // Standard RMSProp update (no momentum)
                            *p -= *lr * g / (avg_buf[j] + *epsilon).sqrt();
                        }
                    }

                    check_nan_inf(param.data(), "RmsProp::step")?;
                }
            }
        }

        Ok(())
    }

    /// Zero all internal state (velocity/moment buffers).
    pub fn zero_state(&mut self) {
        match self {
            Optimizer::Sgd { velocity, .. } => {
                for v in velocity.iter_mut() {
                    v.iter_mut().for_each(|x| *x = 0.0);
                }
            }
            Optimizer::Adam { m, v, t, .. } => {
                for buf in m.iter_mut().chain(v.iter_mut()) {
                    buf.iter_mut().for_each(|x| *x = 0.0);
                }
                *t = 0;
            }
            Optimizer::AdamW { m, v, t, .. } => {
                for buf in m.iter_mut().chain(v.iter_mut()) {
                    buf.iter_mut().for_each(|x| *x = 0.0);
                }
                *t = 0;
            }
            Optimizer::RmsProp {
                running_avg,
                velocity,
                ..
            } => {
                for buf in running_avg.iter_mut().chain(velocity.iter_mut()) {
                    buf.iter_mut().for_each(|x| *x = 0.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sgd_step() {
        let mut opt = Optimizer::sgd(0.1, 0.0).unwrap();
        let mut params = vec![Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap()];
        let grads = vec![Tensor::new(vec![0.1, 0.2, 0.3], vec![3]).unwrap()];

        opt.step(&mut params, &grads).unwrap();

        // param = param - lr * grad = [1.0 - 0.01, 2.0 - 0.02, 3.0 - 0.03]
        assert!((params[0].data()[0] - 0.99).abs() < 1e-6);
        assert!((params[0].data()[1] - 1.98).abs() < 1e-6);
        assert!((params[0].data()[2] - 2.97).abs() < 1e-6);
    }

    #[test]
    fn test_sgd_with_momentum() {
        let mut opt = Optimizer::sgd(0.1, 0.9).unwrap();
        let mut params = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];
        let grads = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];

        // First step: velocity = 0.9*0 + 1.0 = 1.0, param = 1.0 - 0.1*1.0 = 0.9
        opt.step(&mut params, &grads).unwrap();
        assert!((params[0].data()[0] - 0.9).abs() < 1e-6);

        // Second step: velocity = 0.9*1.0 + 1.0 = 1.9, param = 0.9 - 0.1*1.9 = 0.71
        opt.step(&mut params, &grads).unwrap();
        assert!((params[0].data()[0] - 0.71).abs() < 1e-6);
    }

    #[test]
    fn test_adam_step() {
        let mut opt = Optimizer::adam(0.001, 0.9, 0.999, 1e-8);
        let mut params = vec![Tensor::new(vec![1.0, 2.0], vec![2]).unwrap()];
        let grads = vec![Tensor::new(vec![0.5, 0.5], vec![2]).unwrap()];

        opt.step(&mut params, &grads).unwrap();

        // After one step, params should have decreased
        assert!(params[0].data()[0] < 1.0);
        assert!(params[0].data()[1] < 2.0);
    }

    #[test]
    fn test_adamw_weight_decay() {
        let mut opt_adam = Optimizer::adam(0.001, 0.9, 0.999, 1e-8);
        let mut opt_adamw = Optimizer::adamw(0.001, 0.9, 0.999, 1e-8, 0.01);

        let mut params_adam = vec![Tensor::new(vec![5.0], vec![1]).unwrap()];
        let mut params_adamw = vec![Tensor::new(vec![5.0], vec![1]).unwrap()];
        let grads = vec![Tensor::new(vec![0.1], vec![1]).unwrap()];

        opt_adam.step(&mut params_adam, &grads).unwrap();
        opt_adamw.step(&mut params_adamw, &grads).unwrap();

        // AdamW should decay more due to weight decay
        assert!(params_adamw[0].data()[0] < params_adam[0].data()[0]);
    }

    #[test]
    fn test_sgd_invalid_momentum() {
        assert!(Optimizer::sgd(0.1, 1.5).is_err());
        assert!(Optimizer::sgd(0.1, -0.1).is_err());
    }

    #[test]
    fn test_shape_mismatch_error() {
        let mut opt = Optimizer::sgd(0.1, 0.0).unwrap();
        let mut params = vec![Tensor::new(vec![1.0, 2.0], vec![2]).unwrap()];
        let grads = vec![Tensor::new(vec![0.1, 0.2, 0.3], vec![3]).unwrap()];

        assert!(opt.step(&mut params, &grads).is_err());
    }

    #[test]
    fn test_rmsprop_basic_no_momentum() {
        let mut opt = Optimizer::rmsprop(0.01, 0.99, 1e-8, 0.0).unwrap();
        let mut params = vec![Tensor::new(vec![1.0, 2.0, 3.0], vec![3]).unwrap()];
        let grads = vec![Tensor::new(vec![0.1, 0.2, 0.3], vec![3]).unwrap()];

        opt.step(&mut params, &grads).unwrap();

        // After one step, params should have decreased (positive gradients)
        assert!(params[0].data()[0] < 1.0);
        assert!(params[0].data()[1] < 2.0);
        assert!(params[0].data()[2] < 3.0);
    }

    #[test]
    fn test_rmsprop_with_momentum() {
        let mut opt = Optimizer::rmsprop(0.01, 0.99, 1e-8, 0.9).unwrap();
        let mut params = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];
        let grads = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];

        // First step
        opt.step(&mut params, &grads).unwrap();
        let after_first = params[0].data()[0];
        assert!(after_first < 1.0);

        // Second step with momentum should accelerate
        opt.step(&mut params, &grads).unwrap();
        let after_second = params[0].data()[0];
        let second_delta = after_first - after_second;
        let first_delta = 1.0 - after_first;
        // With momentum, second step should be larger than first
        assert!(second_delta > first_delta);
    }

    #[test]
    fn test_rmsprop_running_average_adapts() {
        // With a large constant gradient, the running average should grow,
        // causing the effective step size to decrease over time
        let mut opt = Optimizer::rmsprop(0.1, 0.9, 1e-8, 0.0).unwrap();
        let mut params = vec![Tensor::new(vec![10.0], vec![1]).unwrap()];
        let grads = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];

        opt.step(&mut params, &grads).unwrap();
        let delta1 = 10.0 - params[0].data()[0];

        opt.step(&mut params, &grads).unwrap();
        let val_after_2 = params[0].data()[0];
        let delta2 = (10.0 - delta1) - val_after_2;

        // Second step should be smaller as running_avg grows
        assert!(delta2 < delta1);
    }

    #[test]
    fn test_rmsprop_invalid_alpha() {
        assert!(Optimizer::rmsprop(0.01, 0.0, 1e-8, 0.0).is_err());
        assert!(Optimizer::rmsprop(0.01, 1.5, 1e-8, 0.0).is_err());
        assert!(Optimizer::rmsprop(0.01, -0.1, 1e-8, 0.0).is_err());
    }

    #[test]
    fn test_rmsprop_invalid_momentum() {
        assert!(Optimizer::rmsprop(0.01, 0.99, 1e-8, -0.1).is_err());
        assert!(Optimizer::rmsprop(0.01, 0.99, 1e-8, 1.5).is_err());
    }

    #[test]
    fn test_rmsprop_invalid_epsilon() {
        assert!(Optimizer::rmsprop(0.01, 0.99, 0.0, 0.0).is_err());
        assert!(Optimizer::rmsprop(0.01, 0.99, -1e-8, 0.0).is_err());
    }

    #[test]
    fn test_rmsprop_shape_mismatch() {
        let mut opt = Optimizer::rmsprop(0.01, 0.99, 1e-8, 0.0).unwrap();
        let mut params = vec![Tensor::new(vec![1.0, 2.0], vec![2]).unwrap()];
        let grads = vec![Tensor::new(vec![0.1, 0.2, 0.3], vec![3]).unwrap()];

        assert!(opt.step(&mut params, &grads).is_err());
    }

    #[test]
    fn test_rmsprop_zero_state() {
        let mut opt = Optimizer::rmsprop(0.01, 0.99, 1e-8, 0.9).unwrap();
        let mut params = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];
        let grads = vec![Tensor::new(vec![1.0], vec![1]).unwrap()];

        opt.step(&mut params, &grads).unwrap();
        let val_after_step = params[0].data()[0];

        // Reset state
        opt.zero_state();

        // Step again from same param value — should behave like first step
        let mut params2 = vec![Tensor::new(vec![val_after_step], vec![1]).unwrap()];
        opt.step(&mut params2, &grads).unwrap();

        // The delta should be the same as the first step from 1.0
        let first_delta = 1.0 - val_after_step;
        let second_delta = val_after_step - params2[0].data()[0];
        assert!((first_delta - second_delta).abs() < 1e-6);
    }
}
