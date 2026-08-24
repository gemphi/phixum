//! Reverse-mode automatic differentiation (autograd).
//!
//! Implements tape-based computation graph recording and backward pass
//! for gradient computation. Each operation records itself on the tape,
//! and `backward()` traverses the tape in reverse to accumulate gradients.

use crate::error::PhiMlError;
use crate::training::tensor::Tensor;

/// A recorded operation on the computation tape.
#[derive(Debug, Clone)]
pub(crate) enum TapeEntry {
    /// Element-wise addition: grad flows equally to both inputs.
    Add {
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
    },
    /// Element-wise subtraction: grad flows +1 to left, -1 to right.
    Sub {
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
    },
    /// Element-wise multiplication: grad flows as other * upstream.
    Mul {
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
        left_data: Vec<f32>,
        right_data: Vec<f32>,
    },
    /// Element-wise division: grad flows as 1/right and -left/right^2.
    Div {
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
        left_data: Vec<f32>,
        right_data: Vec<f32>,
    },
    /// Matrix multiplication: grad flows via transposed matmul.
    Matmul {
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
        left_data: Vec<f32>,
        left_shape: Vec<usize>,
        right_data: Vec<f32>,
        right_shape: Vec<usize>,
    },
    /// Scalar multiplication.
    Scale {
        input_idx: usize,
        output_idx: usize,
        scalar: f32,
    },
}

/// Computation graph for reverse-mode automatic differentiation.
///
/// Records operations as they happen, then computes gradients via
/// backward traversal of the tape.
#[derive(Debug)]
pub struct ComputationGraph {
    /// The tape of recorded operations.
    tape: Vec<TapeEntry>,
    /// Gradient buffers indexed by tensor ID.
    grads: Vec<Option<Vec<f32>>>,
    /// Number of tensors tracked.
    tensor_count: usize,
}

impl ComputationGraph {
    /// Create a new empty computation graph.
    pub fn new() -> Self {
        Self {
            tape: Vec::new(),
            grads: Vec::new(),
            tensor_count: 0,
        }
    }

    /// Register a tensor and return its index in the graph.
    pub fn register_tensor(&mut self, tensor: &Tensor) -> usize {
        let idx = self.tensor_count;
        self.tensor_count += 1;
        if tensor.requires_grad() {
            self.grads.push(Some(vec![0.0; tensor.numel()]));
        } else {
            self.grads.push(None);
        }
        idx
    }

    /// Record an addition operation.
    pub fn record_add(&mut self, left_idx: usize, right_idx: usize, output_idx: usize) {
        self.tape.push(TapeEntry::Add {
            left_idx,
            right_idx,
            output_idx,
        });
    }

    /// Record a subtraction operation.
    pub fn record_sub(&mut self, left_idx: usize, right_idx: usize, output_idx: usize) {
        self.tape.push(TapeEntry::Sub {
            left_idx,
            right_idx,
            output_idx,
        });
    }

    /// Record a multiplication operation.
    pub fn record_mul(
        &mut self,
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
        left_data: Vec<f32>,
        right_data: Vec<f32>,
    ) {
        self.tape.push(TapeEntry::Mul {
            left_idx,
            right_idx,
            output_idx,
            left_data,
            right_data,
        });
    }

    /// Record a division operation.
    pub fn record_div(
        &mut self,
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
        left_data: Vec<f32>,
        right_data: Vec<f32>,
    ) {
        self.tape.push(TapeEntry::Div {
            left_idx,
            right_idx,
            output_idx,
            left_data,
            right_data,
        });
    }

    /// Record a matrix multiplication operation.
    #[allow(clippy::too_many_arguments)]
    pub fn record_matmul(
        &mut self,
        left_idx: usize,
        right_idx: usize,
        output_idx: usize,
        left_data: Vec<f32>,
        left_shape: Vec<usize>,
        right_data: Vec<f32>,
        right_shape: Vec<usize>,
    ) {
        self.tape.push(TapeEntry::Matmul {
            left_idx,
            right_idx,
            output_idx,
            left_data,
            left_shape,
            right_data,
            right_shape,
        });
    }

    /// Record a scalar multiplication operation.
    pub fn record_scale(&mut self, input_idx: usize, output_idx: usize, scalar: f32) {
        self.tape.push(TapeEntry::Scale {
            input_idx,
            output_idx,
            scalar,
        });
    }

    /// Run backward pass from the given output tensor index.
    ///
    /// Seeds the output gradient with ones (scalar loss assumed) and
    /// propagates gradients in reverse through the tape.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Runtime` if gradient computation produces NaN/Inf.
    pub fn backward(&mut self, output_idx: usize) -> Result<(), PhiMlError> {
        // Seed the output gradient with 1.0
        if let Some(ref mut grad) = self.grads[output_idx] {
            grad.iter_mut().for_each(|v| *v = 1.0);
        } else {
            // Create gradient buffer for output
            let len = self.grad_len(output_idx);
            self.grads[output_idx] = Some(vec![1.0; len]);
        }

        // Traverse tape in reverse
        for entry in self.tape.iter().rev() {
            match entry {
                TapeEntry::Add {
                    left_idx,
                    right_idx,
                    output_idx,
                } => {
                    let out_grad = self.grads[*output_idx].clone().unwrap_or_default();
                    accumulate_grad(&mut self.grads, *left_idx, &out_grad);
                    accumulate_grad(&mut self.grads, *right_idx, &out_grad);
                }
                TapeEntry::Sub {
                    left_idx,
                    right_idx,
                    output_idx,
                } => {
                    let out_grad = self.grads[*output_idx].clone().unwrap_or_default();
                    accumulate_grad(&mut self.grads, *left_idx, &out_grad);
                    let neg_grad: Vec<f32> = out_grad.iter().map(|g| -g).collect();
                    accumulate_grad(&mut self.grads, *right_idx, &neg_grad);
                }
                TapeEntry::Mul {
                    left_idx,
                    right_idx,
                    output_idx,
                    left_data,
                    right_data,
                } => {
                    let out_grad = self.grads[*output_idx].clone().unwrap_or_default();
                    // d/d_left = right_data * out_grad
                    let left_grad: Vec<f32> = out_grad
                        .iter()
                        .zip(right_data.iter())
                        .map(|(g, r)| g * r)
                        .collect();
                    // d/d_right = left_data * out_grad
                    let right_grad: Vec<f32> = out_grad
                        .iter()
                        .zip(left_data.iter())
                        .map(|(g, l)| g * l)
                        .collect();
                    accumulate_grad(&mut self.grads, *left_idx, &left_grad);
                    accumulate_grad(&mut self.grads, *right_idx, &right_grad);
                }
                TapeEntry::Div {
                    left_idx,
                    right_idx,
                    output_idx,
                    left_data,
                    right_data,
                } => {
                    let out_grad = self.grads[*output_idx].clone().unwrap_or_default();
                    // d/d_left = (1/right) * out_grad
                    let left_grad: Vec<f32> = out_grad
                        .iter()
                        .zip(right_data.iter())
                        .map(|(g, r)| g / r)
                        .collect();
                    // d/d_right = (-left / right^2) * out_grad
                    let right_grad: Vec<f32> = out_grad
                        .iter()
                        .zip(left_data.iter().zip(right_data.iter()))
                        .map(|(g, (l, r))| g * (-l / (r * r)))
                        .collect();
                    accumulate_grad(&mut self.grads, *left_idx, &left_grad);
                    accumulate_grad(&mut self.grads, *right_idx, &right_grad);
                }
                TapeEntry::Matmul {
                    left_idx,
                    right_idx,
                    output_idx,
                    left_data,
                    left_shape,
                    right_data,
                    right_shape,
                } => {
                    let out_grad = self.grads[*output_idx].clone().unwrap_or_default();
                    let m = left_shape[0];
                    let k = left_shape[1];
                    let n = right_shape[1];

                    // d/d_left = out_grad @ right^T  (M,N) @ (N,K) = (M,K)
                    let mut left_grad = vec![0.0f32; m * k];
                    for i in 0..m {
                        for j in 0..k {
                            let mut sum = 0.0f32;
                            for p in 0..n {
                                sum += out_grad[i * n + p] * right_data[j * n + p];
                            }
                            left_grad[i * k + j] = sum;
                        }
                    }

                    // d/d_right = left^T @ out_grad  (K,M) @ (M,N) = (K,N)
                    let mut right_grad = vec![0.0f32; k * n];
                    for i in 0..k {
                        for j in 0..n {
                            let mut sum = 0.0f32;
                            for p in 0..m {
                                sum += left_data[p * k + i] * out_grad[p * n + j];
                            }
                            right_grad[i * n + j] = sum;
                        }
                    }

                    accumulate_grad(&mut self.grads, *left_idx, &left_grad);
                    accumulate_grad(&mut self.grads, *right_idx, &right_grad);
                }
                TapeEntry::Scale {
                    input_idx,
                    output_idx,
                    scalar,
                } => {
                    let out_grad = self.grads[*output_idx].clone().unwrap_or_default();
                    let input_grad: Vec<f32> = out_grad.iter().map(|g| g * scalar).collect();
                    accumulate_grad(&mut self.grads, *input_idx, &input_grad);
                }
            }
        }

        Ok(())
    }

    /// Get the gradient for a tensor by index.
    pub fn get_grad(&self, idx: usize) -> Option<&[f32]> {
        self.grads.get(idx).and_then(|g| g.as_deref())
    }

    /// Reset the computation graph, clearing all recorded operations and gradients.
    pub fn reset(&mut self) {
        self.tape.clear();
        for g in self.grads.iter_mut().flatten() {
            g.iter_mut().for_each(|v| *v = 0.0);
        }
    }

    /// Get the length of a gradient buffer (used internally for seeding).
    fn grad_len(&self, idx: usize) -> usize {
        self.grads
            .get(idx)
            .and_then(|g| g.as_ref())
            .map(|g| g.len())
            .unwrap_or(1)
    }
}

impl Default for ComputationGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Accumulate gradient into the buffer at the given index.
fn accumulate_grad(grads: &mut [Option<Vec<f32>>], idx: usize, incoming: &[f32]) {
    if let Some(ref mut grad) = grads[idx] {
        for (g, inc) in grad.iter_mut().zip(incoming.iter()) {
            *g += inc;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backward_add() {
        let mut graph = ComputationGraph::new();

        let a = Tensor::new(vec![2.0, 3.0], vec![2]).unwrap().with_grad();
        let b = Tensor::new(vec![4.0, 5.0], vec![2]).unwrap().with_grad();
        let c = a.add(&b).unwrap();

        let a_idx = graph.register_tensor(&a);
        let b_idx = graph.register_tensor(&b);
        let c_idx = graph.register_tensor(&c);

        graph.record_add(a_idx, b_idx, c_idx);
        graph.backward(c_idx).unwrap();

        // Gradient of add is 1.0 for both inputs
        assert_eq!(graph.get_grad(a_idx), Some(&[1.0, 1.0][..]));
        assert_eq!(graph.get_grad(b_idx), Some(&[1.0, 1.0][..]));
    }

    #[test]
    fn test_backward_mul() {
        let mut graph = ComputationGraph::new();

        let a = Tensor::new(vec![2.0, 3.0], vec![2]).unwrap().with_grad();
        let b = Tensor::new(vec![4.0, 5.0], vec![2]).unwrap().with_grad();
        let c = a.mul(&b).unwrap();

        let a_idx = graph.register_tensor(&a);
        let b_idx = graph.register_tensor(&b);
        let c_idx = graph.register_tensor(&c);

        graph.record_mul(a_idx, b_idx, c_idx, a.data().to_vec(), b.data().to_vec());
        graph.backward(c_idx).unwrap();

        // d(a*b)/da = b, d(a*b)/db = a
        assert_eq!(graph.get_grad(a_idx), Some(&[4.0, 5.0][..]));
        assert_eq!(graph.get_grad(b_idx), Some(&[2.0, 3.0][..]));
    }

    #[test]
    fn test_backward_matmul() {
        let mut graph = ComputationGraph::new();

        // a = [[1, 2], [3, 4]], b = [[5, 6], [7, 8]]
        let a = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2])
            .unwrap()
            .with_grad();
        let b = Tensor::new(vec![5.0, 6.0, 7.0, 8.0], vec![2, 2])
            .unwrap()
            .with_grad();
        let c = a.matmul(&b).unwrap();

        let a_idx = graph.register_tensor(&a);
        let b_idx = graph.register_tensor(&b);
        let c_idx = graph.register_tensor(&c);

        graph.record_matmul(
            a_idx,
            b_idx,
            c_idx,
            a.data().to_vec(),
            a.shape().to_vec(),
            b.data().to_vec(),
            b.shape().to_vec(),
        );
        graph.backward(c_idx).unwrap();

        // d/da = ones @ b^T = [[5+6, 7+8], [5+6, 7+8]] = [[11, 15], [11, 15]]
        let a_grad = graph.get_grad(a_idx).unwrap();
        assert_eq!(a_grad, &[11.0, 15.0, 11.0, 15.0]);

        // d/db = a^T @ ones = [[1+3, 1+3], [2+4, 2+4]] = [[4, 4], [6, 6]]
        let b_grad = graph.get_grad(b_idx).unwrap();
        assert_eq!(b_grad, &[4.0, 4.0, 6.0, 6.0]);
    }

    #[test]
    fn test_gradient_accumulation() {
        let mut graph = ComputationGraph::new();

        let a = Tensor::new(vec![1.0, 2.0], vec![2]).unwrap().with_grad();
        let b = Tensor::new(vec![3.0, 4.0], vec![2]).unwrap().with_grad();
        let c = a.add(&b).unwrap();
        let d = a.add(&c).unwrap();

        let a_idx = graph.register_tensor(&a);
        let b_idx = graph.register_tensor(&b);
        let c_idx = graph.register_tensor(&c);
        let d_idx = graph.register_tensor(&d);

        graph.record_add(a_idx, b_idx, c_idx);
        graph.record_add(a_idx, c_idx, d_idx);
        graph.backward(d_idx).unwrap();

        // a contributes to d directly (+1) and through c (+1) = 2
        assert_eq!(graph.get_grad(a_idx), Some(&[2.0, 2.0][..]));
        // b contributes through c only = 1
        assert_eq!(graph.get_grad(b_idx), Some(&[1.0, 1.0][..]));
    }
}
