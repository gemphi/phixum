//! MLCompute selection and comparison layers.
//!
//! - `MLCComparisonLayer` performs element-wise comparison between two tensors,
//!   producing a boolean tensor (0.0 or 1.0 values).
//! - `MLCSelectionLayer` performs element-wise ternary selection: for each element,
//!   if condition > 0.5 select from tensor A, else select from tensor B.

use crate::error::PhiMlError;

/// Comparison operations supported by `MLCComparisonLayer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonOp {
    /// a == b (within f64 equality)
    Equal,
    /// a != b
    NotEqual,
    /// a < b
    Less,
    /// a <= b
    LessOrEqual,
    /// a > b
    Greater,
    /// a >= b
    GreaterOrEqual,
}

/// Element-wise comparison layer that compares two input tensors and produces
/// a boolean output tensor with values 0.0 (false) or 1.0 (true).
///
/// Supports operations: Equal, NotEqual, Less, LessOrEqual, Greater, GreaterOrEqual.
///
/// The backward pass produces zero gradients since comparison operations are
/// not differentiable.
#[derive(Debug, Clone)]
pub struct MLCComparisonLayer {
    /// The comparison operation to apply element-wise.
    pub op: ComparisonOp,
}

impl MLCComparisonLayer {
    /// Create a new comparison layer with the specified operation.
    pub fn new(op: ComparisonOp) -> Self {
        Self { op }
    }

    /// Execute the forward pass of element-wise comparison.
    ///
    /// # Arguments
    /// * `a` - First input tensor as a flat f64 slice
    /// * `b` - Second input tensor as a flat f64 slice
    ///
    /// # Returns
    /// A `Vec<f64>` of the same length containing 1.0 where the comparison is true
    /// and 0.0 where it is false.
    ///
    /// # Errors
    /// Returns `PhiMlError::ShapeMismatch` if `a` and `b` have different lengths.
    pub fn forward(&self, a: &[f64], b: &[f64]) -> Result<Vec<f64>, PhiMlError> {
        if a.len() != b.len() {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCComparisonLayer::forward".to_string(),
                message: format!(
                    "Input tensors must have the same shape: a has {} elements, b has {} elements",
                    a.len(),
                    b.len()
                ),
            });
        }

        let output: Vec<f64> = a
            .iter()
            .zip(b.iter())
            .map(|(&av, &bv)| {
                let result = match self.op {
                    ComparisonOp::Equal => av == bv,
                    ComparisonOp::NotEqual => av != bv,
                    ComparisonOp::Less => av < bv,
                    ComparisonOp::LessOrEqual => av <= bv,
                    ComparisonOp::Greater => av > bv,
                    ComparisonOp::GreaterOrEqual => av >= bv,
                };
                if result { 1.0 } else { 0.0 }
            })
            .collect();

        Ok(output)
    }

    /// Execute the backward pass of the comparison layer.
    ///
    /// Comparison operations have zero gradient everywhere (they are not
    /// differentiable), so this returns zero vectors for both inputs.
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of the loss with respect to the layer output
    ///
    /// # Returns
    /// A tuple `(grad_a, grad_b)` where both are zero vectors of the same length
    /// as `grad_output`.
    pub fn backward(&self, grad_output: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let zeros = vec![0.0; grad_output.len()];
        (zeros.clone(), zeros)
    }
}

/// Element-wise ternary selection layer.
///
/// For each element position, if the condition value > 0.5, selects from tensor A;
/// otherwise selects from tensor B. All three inputs (condition, A, B) must have
/// the same shape.
///
/// The backward pass routes gradients to the selected source: gradient flows to A
/// where condition > 0.5, and to B elsewhere.
#[derive(Debug, Clone)]
pub struct MLCSelectionLayer;

impl MLCSelectionLayer {
    /// Create a new selection layer.
    pub fn new() -> Self {
        Self
    }

    /// Execute the forward pass of element-wise ternary selection.
    ///
    /// # Arguments
    /// * `condition` - Condition tensor as a flat f64 slice (values > 0.5 select from `a`)
    /// * `a` - First input tensor (selected where condition > 0.5)
    /// * `b` - Second input tensor (selected where condition <= 0.5)
    ///
    /// # Returns
    /// A `Vec<f64>` where each element is from `a` if the corresponding condition > 0.5,
    /// or from `b` otherwise.
    ///
    /// # Errors
    /// Returns `PhiMlError::ShapeMismatch` if condition, a, and b do not all have
    /// the same length.
    pub fn forward(
        &self,
        condition: &[f64],
        a: &[f64],
        b: &[f64],
    ) -> Result<Vec<f64>, PhiMlError> {
        if condition.len() != a.len() || condition.len() != b.len() {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCSelectionLayer::forward".to_string(),
                message: format!(
                    "All inputs must have identical shapes: condition has {} elements, \
                     a has {} elements, b has {} elements",
                    condition.len(),
                    a.len(),
                    b.len()
                ),
            });
        }

        let output: Vec<f64> = condition
            .iter()
            .zip(a.iter())
            .zip(b.iter())
            .map(|((&c, &av), &bv)| if c > 0.5 { av } else { bv })
            .collect();

        Ok(output)
    }

    /// Execute the backward pass of the selection layer.
    ///
    /// Routes gradients to the selected source: gradient flows to A where
    /// condition > 0.5, and to B elsewhere. The condition tensor receives
    /// zero gradient (it is treated as non-differentiable).
    ///
    /// # Arguments
    /// * `grad_output` - Gradient of the loss with respect to the layer output
    /// * `condition` - The condition tensor from the forward pass
    ///
    /// # Returns
    /// A tuple `(grad_a, grad_b)` where:
    /// - `grad_a[i] = grad_output[i]` if `condition[i] > 0.5`, else 0.0
    /// - `grad_b[i] = grad_output[i]` if `condition[i] <= 0.5`, else 0.0
    ///
    /// # Errors
    /// Returns `PhiMlError::ShapeMismatch` if `grad_output` and `condition` have
    /// different lengths.
    pub fn backward(
        &self,
        grad_output: &[f64],
        condition: &[f64],
    ) -> Result<(Vec<f64>, Vec<f64>), PhiMlError> {
        if grad_output.len() != condition.len() {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCSelectionLayer::backward".to_string(),
                message: format!(
                    "grad_output length ({}) must match condition length ({})",
                    grad_output.len(),
                    condition.len()
                ),
            });
        }

        let mut grad_a = vec![0.0; grad_output.len()];
        let mut grad_b = vec![0.0; grad_output.len()];

        for i in 0..grad_output.len() {
            if condition[i] > 0.5 {
                grad_a[i] = grad_output[i];
            } else {
                grad_b[i] = grad_output[i];
            }
        }

        Ok((grad_a, grad_b))
    }
}

impl Default for MLCSelectionLayer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ─── MLCComparisonLayer tests ───────────────────────────────────────────

    #[test]
    fn test_comparison_equal() {
        let layer = MLCComparisonLayer::new(ComparisonOp::Equal);
        let a = vec![1.0, 2.0, 3.0, 4.0];
        let b = vec![1.0, 3.0, 3.0, 5.0];
        let result = layer.forward(&a, &b).unwrap();
        assert_eq!(result, vec![1.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn test_comparison_not_equal() {
        let layer = MLCComparisonLayer::new(ComparisonOp::NotEqual);
        let a = vec![1.0, 2.0, 3.0, 4.0];
        let b = vec![1.0, 3.0, 3.0, 5.0];
        let result = layer.forward(&a, &b).unwrap();
        assert_eq!(result, vec![0.0, 1.0, 0.0, 1.0]);
    }

    #[test]
    fn test_comparison_less() {
        let layer = MLCComparisonLayer::new(ComparisonOp::Less);
        let a = vec![1.0, 5.0, 3.0, 4.0];
        let b = vec![2.0, 3.0, 3.0, 5.0];
        let result = layer.forward(&a, &b).unwrap();
        assert_eq!(result, vec![1.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn test_comparison_less_or_equal() {
        let layer = MLCComparisonLayer::new(ComparisonOp::LessOrEqual);
        let a = vec![1.0, 5.0, 3.0, 4.0];
        let b = vec![2.0, 3.0, 3.0, 5.0];
        let result = layer.forward(&a, &b).unwrap();
        assert_eq!(result, vec![1.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn test_comparison_greater() {
        let layer = MLCComparisonLayer::new(ComparisonOp::Greater);
        let a = vec![1.0, 5.0, 3.0, 4.0];
        let b = vec![2.0, 3.0, 3.0, 5.0];
        let result = layer.forward(&a, &b).unwrap();
        assert_eq!(result, vec![0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn test_comparison_greater_or_equal() {
        let layer = MLCComparisonLayer::new(ComparisonOp::GreaterOrEqual);
        let a = vec![1.0, 5.0, 3.0, 4.0];
        let b = vec![2.0, 3.0, 3.0, 5.0];
        let result = layer.forward(&a, &b).unwrap();
        assert_eq!(result, vec![0.0, 1.0, 1.0, 0.0]);
    }

    #[test]
    fn test_comparison_shape_mismatch() {
        let layer = MLCComparisonLayer::new(ComparisonOp::Equal);
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0];
        let result = layer.forward(&a, &b);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("same shape"));
    }

    #[test]
    fn test_comparison_empty_tensors() {
        let layer = MLCComparisonLayer::new(ComparisonOp::Equal);
        let a: Vec<f64> = vec![];
        let b: Vec<f64> = vec![];
        let result = layer.forward(&a, &b).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_comparison_backward_zero_gradients() {
        let layer = MLCComparisonLayer::new(ComparisonOp::Less);
        let grad_output = vec![1.0, 2.0, 3.0, 4.0];
        let (grad_a, grad_b) = layer.backward(&grad_output);
        assert_eq!(grad_a, vec![0.0, 0.0, 0.0, 0.0]);
        assert_eq!(grad_b, vec![0.0, 0.0, 0.0, 0.0]);
    }

    // ─── MLCSelectionLayer tests ────────────────────────────────────────────

    #[test]
    fn test_selection_basic() {
        let layer = MLCSelectionLayer::new();
        let condition = vec![1.0, 0.0, 1.0, 0.0];
        let a = vec![10.0, 20.0, 30.0, 40.0];
        let b = vec![50.0, 60.0, 70.0, 80.0];
        let result = layer.forward(&condition, &a, &b).unwrap();
        assert_eq!(result, vec![10.0, 60.0, 30.0, 80.0]);
    }

    #[test]
    fn test_selection_threshold_boundary() {
        let layer = MLCSelectionLayer::new();
        // 0.5 is NOT > 0.5, so it selects from b
        // 0.51 IS > 0.5, so it selects from a
        let condition = vec![0.5, 0.51, 0.49, 1.0];
        let a = vec![1.0, 2.0, 3.0, 4.0];
        let b = vec![5.0, 6.0, 7.0, 8.0];
        let result = layer.forward(&condition, &a, &b).unwrap();
        assert_eq!(result, vec![5.0, 2.0, 7.0, 4.0]);
    }

    #[test]
    fn test_selection_all_from_a() {
        let layer = MLCSelectionLayer::new();
        let condition = vec![1.0, 1.0, 1.0];
        let a = vec![10.0, 20.0, 30.0];
        let b = vec![40.0, 50.0, 60.0];
        let result = layer.forward(&condition, &a, &b).unwrap();
        assert_eq!(result, vec![10.0, 20.0, 30.0]);
    }

    #[test]
    fn test_selection_all_from_b() {
        let layer = MLCSelectionLayer::new();
        let condition = vec![0.0, 0.0, 0.0];
        let a = vec![10.0, 20.0, 30.0];
        let b = vec![40.0, 50.0, 60.0];
        let result = layer.forward(&condition, &a, &b).unwrap();
        assert_eq!(result, vec![40.0, 50.0, 60.0]);
    }

    #[test]
    fn test_selection_shape_mismatch_condition() {
        let layer = MLCSelectionLayer::new();
        let condition = vec![1.0, 0.0];
        let a = vec![10.0, 20.0, 30.0];
        let b = vec![40.0, 50.0, 60.0];
        let result = layer.forward(&condition, &a, &b);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("identical shapes"));
    }

    #[test]
    fn test_selection_shape_mismatch_b() {
        let layer = MLCSelectionLayer::new();
        let condition = vec![1.0, 0.0, 1.0];
        let a = vec![10.0, 20.0, 30.0];
        let b = vec![40.0, 50.0];
        let result = layer.forward(&condition, &a, &b);
        assert!(result.is_err());
    }

    #[test]
    fn test_selection_empty_tensors() {
        let layer = MLCSelectionLayer::new();
        let condition: Vec<f64> = vec![];
        let a: Vec<f64> = vec![];
        let b: Vec<f64> = vec![];
        let result = layer.forward(&condition, &a, &b).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_selection_backward_routes_gradients() {
        let layer = MLCSelectionLayer::new();
        let grad_output = vec![1.0, 2.0, 3.0, 4.0];
        let condition = vec![1.0, 0.0, 1.0, 0.0];
        let (grad_a, grad_b) = layer.backward(&grad_output, &condition).unwrap();
        // Gradient routes to a where condition > 0.5
        assert_eq!(grad_a, vec![1.0, 0.0, 3.0, 0.0]);
        // Gradient routes to b where condition <= 0.5
        assert_eq!(grad_b, vec![0.0, 2.0, 0.0, 4.0]);
    }

    #[test]
    fn test_selection_backward_shape_mismatch() {
        let layer = MLCSelectionLayer::new();
        let grad_output = vec![1.0, 2.0, 3.0];
        let condition = vec![1.0, 0.0];
        let result = layer.backward(&grad_output, &condition);
        assert!(result.is_err());
    }

    // ─── Composition tests ──────────────────────────────────────────────────

    #[test]
    fn test_comparison_then_selection() {
        // Compare a > b, then select from a where true, b where false
        let comparison = MLCComparisonLayer::new(ComparisonOp::Greater);
        let selection = MLCSelectionLayer::new();

        let a = vec![5.0, 1.0, 8.0, 2.0];
        let b = vec![3.0, 4.0, 6.0, 9.0];

        let condition = comparison.forward(&a, &b).unwrap();
        // a > b: [true, false, true, false] -> [1.0, 0.0, 1.0, 0.0]
        assert_eq!(condition, vec![1.0, 0.0, 1.0, 0.0]);

        let result = selection.forward(&condition, &a, &b).unwrap();
        // Select a where condition > 0.5, else b
        // [5.0, 4.0, 8.0, 9.0]
        assert_eq!(result, vec![5.0, 4.0, 8.0, 9.0]);
    }

    #[test]
    fn test_comparison_equal_then_selection() {
        let comparison = MLCComparisonLayer::new(ComparisonOp::Equal);
        let selection = MLCSelectionLayer::new();

        let a = vec![1.0, 2.0, 3.0, 4.0];
        let b = vec![1.0, 5.0, 3.0, 6.0];

        let condition = comparison.forward(&a, &b).unwrap();
        assert_eq!(condition, vec![1.0, 0.0, 1.0, 0.0]);

        let result = selection.forward(&condition, &a, &b).unwrap();
        // Where equal: select from a (same value anyway), else from b
        assert_eq!(result, vec![1.0, 5.0, 3.0, 6.0]);
    }
}
