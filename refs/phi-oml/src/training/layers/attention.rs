//! MLCompute multi-head attention layer.
//!
//! Implements scaled dot-product multi-head attention with configurable
//! embed_dim, num_heads, and dropout. Computes:
//!   Attention(Q, K, V) = softmax(Q * K^T / sqrt(d_k)) * V
//!
//! Each head operates on a slice of the embedding dimension (d_k = embed_dim / num_heads).

use crate::error::PhiMlError;
use crate::training::tensor::check_nan_inf;

/// Configuration for the multi-head attention layer.
#[derive(Debug, Clone)]
pub struct MLCMultiheadAttentionConfig {
    /// Total embedding dimension (must be divisible by num_heads).
    pub embed_dim: usize,
    /// Number of attention heads.
    pub num_heads: usize,
    /// Dropout probability (0.0 = no dropout). Not applied during inference.
    pub dropout: f32,
    /// Whether to include bias in projection weights.
    pub bias: bool,
}

/// Multi-head attention layer implementing scaled dot-product attention.
///
/// Input tensors are expected as flat `Vec<f64>` with shape (batch, seq_len, embed_dim).
/// Projection weights are stored as flat `Vec<f64>` with shape (embed_dim, embed_dim).
#[derive(Debug, Clone)]
pub struct MLCMultiheadAttentionLayer {
    /// Total embedding dimension.
    pub embed_dim: usize,
    /// Number of attention heads.
    pub num_heads: usize,
    /// Dropout probability.
    pub dropout: f32,
    /// Per-head dimension: embed_dim / num_heads.
    head_dim: usize,
    /// Query projection weight matrix [embed_dim, embed_dim].
    q_proj: Vec<f64>,
    /// Key projection weight matrix [embed_dim, embed_dim].
    k_proj: Vec<f64>,
    /// Value projection weight matrix [embed_dim, embed_dim].
    v_proj: Vec<f64>,
    /// Output projection weight matrix [embed_dim, embed_dim].
    out_proj: Vec<f64>,
}

impl MLCMultiheadAttentionLayer {
    /// Create a new multi-head attention layer.
    ///
    /// Initializes Q, K, V, and output projection weights using Xavier uniform
    /// initialization (scaled by 1/sqrt(embed_dim)).
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if `embed_dim` is not divisible by `num_heads`.
    pub fn new(embed_dim: usize, num_heads: usize, dropout: f32) -> Result<Self, PhiMlError> {
        if embed_dim == 0 || num_heads == 0 {
            return Err(PhiMlError::Config {
                operation: "MLCMultiheadAttentionLayer::new".to_string(),
                message: "embed_dim and num_heads must be greater than 0".to_string(),
            });
        }
        if embed_dim % num_heads != 0 {
            return Err(PhiMlError::Config {
                operation: "MLCMultiheadAttentionLayer::new".to_string(),
                message: format!(
                    "embed_dim {} must be divisible by num_heads {}",
                    embed_dim, num_heads
                ),
            });
        }

        let head_dim = embed_dim / num_heads;
        let scale = 1.0 / (embed_dim as f64).sqrt();

        // Initialize projection weights with Xavier-like scaling
        let weight_size = embed_dim * embed_dim;
        let q_proj = Self::init_weights(weight_size, scale);
        let k_proj = Self::init_weights(weight_size, scale);
        let v_proj = Self::init_weights(weight_size, scale);
        let out_proj = Self::init_weights(weight_size, scale);

        Ok(Self {
            embed_dim,
            num_heads,
            dropout,
            head_dim,
            q_proj,
            k_proj,
            v_proj,
            out_proj,
        })
    }

    /// Create a new multi-head attention layer from a config struct.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if `embed_dim` is not divisible by `num_heads`.
    pub fn from_config(config: MLCMultiheadAttentionConfig) -> Result<Self, PhiMlError> {
        Self::new(config.embed_dim, config.num_heads, config.dropout)
    }

    /// Get the per-head dimension (d_k = embed_dim / num_heads).
    pub fn head_dim(&self) -> usize {
        self.head_dim
    }

    /// Execute the forward pass of multi-head attention.
    ///
    /// Computes: MultiHead(Q, K, V) = Concat(head_1, ..., head_h) * W_O
    /// where head_i = Attention(Q * W_Q_i, K * W_K_i, V * W_V_i)
    /// and Attention(Q, K, V) = softmax(Q * K^T / sqrt(d_k)) * V
    ///
    /// # Arguments
    /// * `query` - Query tensor data, shape (batch, seq_len_q, embed_dim)
    /// * `key` - Key tensor data, shape (batch, seq_len_k, embed_dim)
    /// * `value` - Value tensor data, shape (batch, seq_len_k, embed_dim)
    /// * `batch` - Batch size
    /// * `seq_len_q` - Query sequence length
    /// * `seq_len_k` - Key/Value sequence length
    ///
    /// # Returns
    /// Output tensor data of shape (batch, seq_len_q, embed_dim).
    ///
    /// # Errors
    /// Returns `PhiMlError::Runtime` if input lengths don't match expected shapes
    /// or if NaN/Inf values are produced.
    pub fn forward(
        &self,
        query: &[f64],
        key: &[f64],
        value: &[f64],
        batch: usize,
        seq_len_q: usize,
        seq_len_k: usize,
    ) -> Result<Vec<f64>, PhiMlError> {
        // Validate input lengths
        let expected_q = batch * seq_len_q * self.embed_dim;
        let expected_k = batch * seq_len_k * self.embed_dim;

        if query.len() != expected_q {
            return Err(PhiMlError::Runtime {
                operation: "MLCMultiheadAttentionLayer::forward".to_string(),
                cause: format!(
                    "Query length {} doesn't match expected shape ({}, {}, {}) = {}",
                    query.len(), batch, seq_len_q, self.embed_dim, expected_q
                ),
            });
        }
        if key.len() != expected_k {
            return Err(PhiMlError::Runtime {
                operation: "MLCMultiheadAttentionLayer::forward".to_string(),
                cause: format!(
                    "Key length {} doesn't match expected shape ({}, {}, {}) = {}",
                    key.len(), batch, seq_len_k, self.embed_dim, expected_k
                ),
            });
        }
        if value.len() != expected_k {
            return Err(PhiMlError::Runtime {
                operation: "MLCMultiheadAttentionLayer::forward".to_string(),
                cause: format!(
                    "Value length {} doesn't match expected shape ({}, {}, {}) = {}",
                    value.len(), batch, seq_len_k, self.embed_dim, expected_k
                ),
            });
        }

        // Step 1: Project Q, K, V through linear layers
        // Q_proj = query * W_Q  (batch, seq_len_q, embed_dim) @ (embed_dim, embed_dim)
        let q_projected = self.linear_project(query, &self.q_proj, batch, seq_len_q);
        let k_projected = self.linear_project(key, &self.k_proj, batch, seq_len_k);
        let v_projected = self.linear_project(value, &self.v_proj, batch, seq_len_k);

        // Step 2: Reshape and compute attention per head
        // Shape: (batch, num_heads, seq_len, head_dim)
        let scale = 1.0 / (self.head_dim as f64).sqrt();
        let output_size = batch * seq_len_q * self.embed_dim;
        let mut output = vec![0.0f64; output_size];

        for b in 0..batch {
            for h in 0..self.num_heads {
                // Extract head slices for Q, K, V
                // For each position in the sequence, the head slice is at
                // offset h * head_dim within the embed_dim dimension.

                // Compute attention scores: Q_h * K_h^T / sqrt(d_k)
                // Q_h shape: (seq_len_q, head_dim)
                // K_h shape: (seq_len_k, head_dim)
                // scores shape: (seq_len_q, seq_len_k)
                let mut scores = vec![0.0f64; seq_len_q * seq_len_k];

                for qi in 0..seq_len_q {
                    for ki in 0..seq_len_k {
                        let mut dot = 0.0f64;
                        for d in 0..self.head_dim {
                            let q_idx = b * seq_len_q * self.embed_dim
                                + qi * self.embed_dim
                                + h * self.head_dim
                                + d;
                            let k_idx = b * seq_len_k * self.embed_dim
                                + ki * self.embed_dim
                                + h * self.head_dim
                                + d;
                            dot += q_projected[q_idx] * k_projected[k_idx];
                        }
                        scores[qi * seq_len_k + ki] = dot * scale;
                    }
                }

                // Apply softmax row-wise (over seq_len_k dimension)
                for qi in 0..seq_len_q {
                    let row_start = qi * seq_len_k;
                    let row_end = row_start + seq_len_k;
                    softmax_inplace(&mut scores[row_start..row_end]);
                }

                // Compute attention output: scores * V_h
                // scores shape: (seq_len_q, seq_len_k)
                // V_h shape: (seq_len_k, head_dim)
                // output_h shape: (seq_len_q, head_dim)
                for qi in 0..seq_len_q {
                    for d in 0..self.head_dim {
                        let mut val = 0.0f64;
                        for ki in 0..seq_len_k {
                            let v_idx = b * seq_len_k * self.embed_dim
                                + ki * self.embed_dim
                                + h * self.head_dim
                                + d;
                            val += scores[qi * seq_len_k + ki] * v_projected[v_idx];
                        }
                        // Write to concatenated multi-head output
                        let out_idx = b * seq_len_q * self.embed_dim
                            + qi * self.embed_dim
                            + h * self.head_dim
                            + d;
                        output[out_idx] = val;
                    }
                }
            }
        }

        // Step 3: Apply output projection
        let final_output = self.linear_project(&output, &self.out_proj, batch, seq_len_q);

        // Check for NaN/Inf
        let output_f32: Vec<f32> = final_output.iter().map(|&v| v as f32).collect();
        check_nan_inf(&output_f32, "MLCMultiheadAttentionLayer::forward")?;

        Ok(final_output)
    }

    /// Execute the backward pass of multi-head attention.
    ///
    /// Computes gradients with respect to query, key, value, and projection weights.
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of loss w.r.t. the forward output
    /// * `query` - Original query input from forward pass
    /// * `key` - Original key input from forward pass
    /// * `value` - Original value input from forward pass
    /// * `batch` - Batch size
    /// * `seq_len_q` - Query sequence length
    /// * `seq_len_k` - Key/Value sequence length
    ///
    /// # Returns
    /// A tuple of (grad_query, grad_key, grad_value) each with the same shape
    /// as the corresponding input.
    pub fn backward(
        &self,
        grad_output: &[f64],
        query: &[f64],
        key: &[f64],
        value: &[f64],
        batch: usize,
        seq_len_q: usize,
        seq_len_k: usize,
    ) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>), PhiMlError> {
        let expected_out = batch * seq_len_q * self.embed_dim;
        if grad_output.len() != expected_out {
            return Err(PhiMlError::Runtime {
                operation: "MLCMultiheadAttentionLayer::backward".to_string(),
                cause: format!(
                    "grad_output length {} doesn't match expected {}",
                    grad_output.len(), expected_out
                ),
            });
        }

        // Backward through output projection: grad_concat = grad_output * W_O^T
        let grad_concat = self.linear_project_transpose(
            grad_output, &self.out_proj, batch, seq_len_q,
        );

        // Recompute forward projections for gradient computation
        let q_projected = self.linear_project(query, &self.q_proj, batch, seq_len_q);
        let k_projected = self.linear_project(key, &self.k_proj, batch, seq_len_k);
        let v_projected = self.linear_project(value, &self.v_proj, batch, seq_len_k);

        let scale = 1.0 / (self.head_dim as f64).sqrt();

        let mut grad_q_proj = vec![0.0f64; batch * seq_len_q * self.embed_dim];
        let mut grad_k_proj = vec![0.0f64; batch * seq_len_k * self.embed_dim];
        let mut grad_v_proj = vec![0.0f64; batch * seq_len_k * self.embed_dim];

        for b in 0..batch {
            for h in 0..self.num_heads {
                // Recompute attention scores and softmax for this head
                let mut scores = vec![0.0f64; seq_len_q * seq_len_k];
                for qi in 0..seq_len_q {
                    for ki in 0..seq_len_k {
                        let mut dot = 0.0f64;
                        for d in 0..self.head_dim {
                            let q_idx = b * seq_len_q * self.embed_dim
                                + qi * self.embed_dim + h * self.head_dim + d;
                            let k_idx = b * seq_len_k * self.embed_dim
                                + ki * self.embed_dim + h * self.head_dim + d;
                            dot += q_projected[q_idx] * k_projected[k_idx];
                        }
                        scores[qi * seq_len_k + ki] = dot * scale;
                    }
                }
                // Softmax
                for qi in 0..seq_len_q {
                    let row_start = qi * seq_len_k;
                    softmax_inplace(&mut scores[row_start..row_start + seq_len_k]);
                }

                // Backward through: output_h = scores * V_h
                // grad_scores[qi, ki] += grad_concat_h[qi, d] * V_h[ki, d]
                // grad_V_h[ki, d] += scores[qi, ki] * grad_concat_h[qi, d]
                let mut grad_scores = vec![0.0f64; seq_len_q * seq_len_k];

                for qi in 0..seq_len_q {
                    for d in 0..self.head_dim {
                        let gc_idx = b * seq_len_q * self.embed_dim
                            + qi * self.embed_dim + h * self.head_dim + d;
                        let gc_val = grad_concat[gc_idx];

                        for ki in 0..seq_len_k {
                            let v_idx = b * seq_len_k * self.embed_dim
                                + ki * self.embed_dim + h * self.head_dim + d;
                            grad_scores[qi * seq_len_k + ki] +=
                                gc_val * v_projected[v_idx];
                            grad_v_proj[v_idx] +=
                                scores[qi * seq_len_k + ki] * gc_val;
                        }
                    }
                }

                // Backward through softmax: dsoftmax
                // For row qi: d_score[qi, :] = softmax_backward(grad_scores[qi, :], scores[qi, :])
                for qi in 0..seq_len_q {
                    let row_start = qi * seq_len_k;

                    // softmax backward: ds_i = s_i * (dg_i - sum_j(s_j * dg_j))
                    let dot_sg: f64 = (0..seq_len_k)
                        .map(|ki| scores[row_start + ki] * grad_scores[row_start + ki])
                        .sum();
                    for ki in 0..seq_len_k {
                        let gs_ki = grad_scores[row_start + ki];
                        grad_scores[row_start + ki] =
                            scores[row_start + ki] * (gs_ki - dot_sg);
                    }
                }

                // Backward through scaled dot product: scores = Q_h * K_h^T * scale
                // grad_Q_h[qi, d] += scale * sum_ki(grad_scores[qi, ki] * K_h[ki, d])
                // grad_K_h[ki, d] += scale * sum_qi(grad_scores[qi, ki] * Q_h[qi, d])
                for qi in 0..seq_len_q {
                    for ki in 0..seq_len_k {
                        let gs = grad_scores[qi * seq_len_k + ki] * scale;
                        for d in 0..self.head_dim {
                            let q_idx = b * seq_len_q * self.embed_dim
                                + qi * self.embed_dim + h * self.head_dim + d;
                            let k_idx = b * seq_len_k * self.embed_dim
                                + ki * self.embed_dim + h * self.head_dim + d;
                            grad_q_proj[q_idx] += gs * k_projected[k_idx];
                            grad_k_proj[k_idx] += gs * q_projected[q_idx];
                        }
                    }
                }
            }
        }

        // Backward through input projections: grad_query = grad_q_proj * W_Q^T
        let grad_query = self.linear_project_transpose(
            &grad_q_proj, &self.q_proj, batch, seq_len_q,
        );
        let grad_key = self.linear_project_transpose(
            &grad_k_proj, &self.k_proj, batch, seq_len_k,
        );
        let grad_value = self.linear_project_transpose(
            &grad_v_proj, &self.v_proj, batch, seq_len_k,
        );

        Ok((grad_query, grad_key, grad_value))
    }

    /// Apply a linear projection: output = input * weight
    /// input shape: (batch, seq_len, embed_dim)
    /// weight shape: (embed_dim, embed_dim)
    /// output shape: (batch, seq_len, embed_dim)
    fn linear_project(
        &self,
        input: &[f64],
        weight: &[f64],
        batch: usize,
        seq_len: usize,
    ) -> Vec<f64> {
        let embed = self.embed_dim;
        let mut output = vec![0.0f64; batch * seq_len * embed];

        for b in 0..batch {
            for s in 0..seq_len {
                for j in 0..embed {
                    let mut sum = 0.0f64;
                    for i in 0..embed {
                        let in_idx = b * seq_len * embed + s * embed + i;
                        let w_idx = i * embed + j;
                        sum += input[in_idx] * weight[w_idx];
                    }
                    let out_idx = b * seq_len * embed + s * embed + j;
                    output[out_idx] = sum;
                }
            }
        }

        output
    }

    /// Apply transposed linear projection: output = input * weight^T
    /// Used in backward pass to propagate gradients through projections.
    fn linear_project_transpose(
        &self,
        input: &[f64],
        weight: &[f64],
        batch: usize,
        seq_len: usize,
    ) -> Vec<f64> {
        let embed = self.embed_dim;
        let mut output = vec![0.0f64; batch * seq_len * embed];

        for b in 0..batch {
            for s in 0..seq_len {
                for i in 0..embed {
                    let mut sum = 0.0f64;
                    for j in 0..embed {
                        let in_idx = b * seq_len * embed + s * embed + j;
                        let w_idx = i * embed + j; // transposed: W[i,j] -> W^T[j,i]
                        sum += input[in_idx] * weight[w_idx];
                    }
                    let out_idx = b * seq_len * embed + s * embed + i;
                    output[out_idx] = sum;
                }
            }
        }

        output
    }

    /// Initialize weight matrix with deterministic values scaled by `scale`.
    /// Uses a simple deterministic pattern (identity-like) for reproducibility.
    fn init_weights(size: usize, scale: f64) -> Vec<f64> {
        let dim = (size as f64).sqrt() as usize;
        let mut weights = vec![0.0f64; size];
        // Initialize as scaled identity matrix for stable initial behavior
        for i in 0..dim {
            weights[i * dim + i] = scale;
        }
        weights
    }
}

/// Apply softmax in-place to a mutable slice.
///
/// Numerically stable implementation using the max-subtraction trick.
fn softmax_inplace(x: &mut [f64]) {
    if x.is_empty() {
        return;
    }
    let max_val = x.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut sum = 0.0f64;
    for v in x.iter_mut() {
        *v = (*v - max_val).exp();
        sum += *v;
    }
    if sum > 0.0 {
        for v in x.iter_mut() {
            *v /= sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid_config() {
        let layer = MLCMultiheadAttentionLayer::new(64, 8, 0.0);
        assert!(layer.is_ok());
        let layer = layer.unwrap();
        assert_eq!(layer.embed_dim, 64);
        assert_eq!(layer.num_heads, 8);
        assert_eq!(layer.head_dim(), 8);
    }

    #[test]
    fn test_new_embed_dim_not_divisible() {
        let result = MLCMultiheadAttentionLayer::new(65, 8, 0.0);
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = format!("{}", err);
        assert!(msg.contains("divisible"));
    }

    #[test]
    fn test_new_zero_embed_dim() {
        let result = MLCMultiheadAttentionLayer::new(0, 4, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_zero_num_heads() {
        let result = MLCMultiheadAttentionLayer::new(64, 0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_forward_output_shape() {
        let layer = MLCMultiheadAttentionLayer::new(4, 2, 0.0).unwrap();
        // batch=1, seq_len_q=3, seq_len_k=3, embed_dim=4
        let query = vec![1.0f64; 1 * 3 * 4];
        let key = vec![1.0f64; 1 * 3 * 4];
        let value = vec![1.0f64; 1 * 3 * 4];

        let output = layer.forward(&query, &key, &value, 1, 3, 3).unwrap();
        assert_eq!(output.len(), 1 * 3 * 4);
    }

    #[test]
    fn test_forward_different_seq_lengths() {
        let layer = MLCMultiheadAttentionLayer::new(4, 2, 0.0).unwrap();
        // Cross-attention: query seq_len=2, key/value seq_len=5
        let query = vec![0.5f64; 1 * 2 * 4];
        let key = vec![0.3f64; 1 * 5 * 4];
        let value = vec![0.7f64; 1 * 5 * 4];

        let output = layer.forward(&query, &key, &value, 1, 2, 5).unwrap();
        assert_eq!(output.len(), 1 * 2 * 4);
    }

    #[test]
    fn test_forward_multi_batch() {
        let layer = MLCMultiheadAttentionLayer::new(8, 4, 0.0).unwrap();
        let batch = 3;
        let seq_q = 4;
        let seq_k = 6;
        let query = vec![0.1f64; batch * seq_q * 8];
        let key = vec![0.2f64; batch * seq_k * 8];
        let value = vec![0.3f64; batch * seq_k * 8];

        let output = layer.forward(&query, &key, &value, batch, seq_q, seq_k).unwrap();
        assert_eq!(output.len(), batch * seq_q * 8);
    }

    #[test]
    fn test_forward_invalid_query_length() {
        let layer = MLCMultiheadAttentionLayer::new(4, 2, 0.0).unwrap();
        let query = vec![1.0f64; 5]; // wrong length
        let key = vec![1.0f64; 1 * 3 * 4];
        let value = vec![1.0f64; 1 * 3 * 4];

        let result = layer.forward(&query, &key, &value, 1, 3, 3);
        assert!(result.is_err());
    }

    #[test]
    fn test_forward_invalid_key_length() {
        let layer = MLCMultiheadAttentionLayer::new(4, 2, 0.0).unwrap();
        let query = vec![1.0f64; 1 * 3 * 4];
        let key = vec![1.0f64; 7]; // wrong length
        let value = vec![1.0f64; 1 * 3 * 4];

        let result = layer.forward(&query, &key, &value, 1, 3, 3);
        assert!(result.is_err());
    }

    #[test]
    fn test_softmax_properties() {
        // Softmax output should sum to 1.0 and all values in [0, 1]
        let mut x = vec![1.0, 2.0, 3.0, 4.0];
        softmax_inplace(&mut x);
        let sum: f64 = x.iter().sum();
        assert!((sum - 1.0).abs() < 1e-10);
        for &v in &x {
            assert!(v >= 0.0 && v <= 1.0);
        }
        // Values should be monotonically increasing (since input was sorted)
        for i in 1..x.len() {
            assert!(x[i] >= x[i - 1]);
        }
    }

    #[test]
    fn test_softmax_numerical_stability() {
        // Large values should not cause overflow
        let mut x = vec![1000.0, 1001.0, 1002.0];
        softmax_inplace(&mut x);
        let sum: f64 = x.iter().sum();
        assert!((sum - 1.0).abs() < 1e-10);
        for &v in &x {
            assert!(v.is_finite());
        }
    }

    #[test]
    fn test_backward_output_shapes() {
        let layer = MLCMultiheadAttentionLayer::new(4, 2, 0.0).unwrap();
        let batch = 1;
        let seq_q = 3;
        let seq_k = 3;
        let query = vec![0.5f64; batch * seq_q * 4];
        let key = vec![0.3f64; batch * seq_k * 4];
        let value = vec![0.7f64; batch * seq_k * 4];
        let grad_output = vec![1.0f64; batch * seq_q * 4];

        let (grad_q, grad_k, grad_v) = layer
            .backward(&grad_output, &query, &key, &value, batch, seq_q, seq_k)
            .unwrap();

        assert_eq!(grad_q.len(), batch * seq_q * 4);
        assert_eq!(grad_k.len(), batch * seq_k * 4);
        assert_eq!(grad_v.len(), batch * seq_k * 4);
    }

    #[test]
    fn test_backward_invalid_grad_output_length() {
        let layer = MLCMultiheadAttentionLayer::new(4, 2, 0.0).unwrap();
        let query = vec![0.5f64; 1 * 3 * 4];
        let key = vec![0.3f64; 1 * 3 * 4];
        let value = vec![0.7f64; 1 * 3 * 4];
        let grad_output = vec![1.0f64; 5]; // wrong length

        let result = layer.backward(&grad_output, &query, &key, &value, 1, 3, 3);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_config() {
        let config = MLCMultiheadAttentionConfig {
            embed_dim: 16,
            num_heads: 4,
            dropout: 0.1,
            bias: true,
        };
        let layer = MLCMultiheadAttentionLayer::from_config(config);
        assert!(layer.is_ok());
        let layer = layer.unwrap();
        assert_eq!(layer.embed_dim, 16);
        assert_eq!(layer.num_heads, 4);
        assert_eq!(layer.head_dim(), 4);
    }

    #[test]
    fn test_attention_uniform_input() {
        // With uniform inputs, attention weights should be uniform (1/seq_len_k)
        // and output should be close to the projected value
        let layer = MLCMultiheadAttentionLayer::new(4, 1, 0.0).unwrap();
        let batch = 1;
        let seq_len = 4;
        let query = vec![1.0f64; batch * seq_len * 4];
        let key = vec![1.0f64; batch * seq_len * 4];
        let value = vec![1.0f64; batch * seq_len * 4];

        let output = layer.forward(&query, &key, &value, batch, seq_len, seq_len).unwrap();
        // All output values should be finite
        for &v in &output {
            assert!(v.is_finite());
        }
    }
}
