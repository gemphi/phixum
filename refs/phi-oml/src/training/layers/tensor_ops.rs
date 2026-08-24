//! MLCompute tensor manipulation layers: concatenation, split, slice, gather, scatter.
//!
//! These layers operate on flat `Vec<f64>` data with explicit shape metadata,
//! matching the pattern used by other MLCompute layers in this module.

use crate::error::PhiMlError;

/// Concatenates multiple tensors along a specified axis.
///
/// All input tensors must have the same shape except along the concatenation axis.
/// The output axis size equals the sum of input axis sizes.
pub struct MLCConcatenationLayer;

impl MLCConcatenationLayer {
    /// Concatenate input tensors along the given axis.
    ///
    /// # Arguments
    /// * `inputs` - Slice of input tensor data references
    /// * `shapes` - Shapes corresponding to each input tensor
    /// * `axis` - The axis along which to concatenate
    ///
    /// # Returns
    /// A tuple of (output_data, output_shape).
    ///
    /// # Errors
    /// - `ShapeMismatch` if shapes differ on non-concatenation axes
    /// - `Config` if axis is out of bounds or inputs are empty
    pub fn concatenate(
        inputs: &[&[f64]],
        shapes: &[Vec<usize>],
        axis: usize,
    ) -> Result<(Vec<f64>, Vec<usize>), PhiMlError> {
        if inputs.is_empty() || shapes.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLCConcatenationLayer::concatenate".to_string(),
                message: "At least one input tensor is required".to_string(),
            });
        }
        if inputs.len() != shapes.len() {
            return Err(PhiMlError::Config {
                operation: "MLCConcatenationLayer::concatenate".to_string(),
                message: "inputs and shapes must have the same length".to_string(),
            });
        }

        let ndim = shapes[0].len();
        if axis >= ndim {
            return Err(PhiMlError::Config {
                operation: "MLCConcatenationLayer::concatenate".to_string(),
                message: format!(
                    "axis {} is out of bounds for tensor with {} dimensions",
                    axis, ndim
                ),
            });
        }

        // Validate all shapes match except on the concatenation axis
        for (i, shape) in shapes.iter().enumerate() {
            if shape.len() != ndim {
                return Err(PhiMlError::ShapeMismatch {
                    operation: "MLCConcatenationLayer::concatenate".to_string(),
                    message: format!(
                        "Input {} has {} dimensions, expected {}",
                        i, shape.len(), ndim
                    ),
                });
            }
            for (dim, (&s, &ref_s)) in shape.iter().zip(shapes[0].iter()).enumerate() {
                if dim != axis && s != ref_s {
                    return Err(PhiMlError::ShapeMismatch {
                        operation: "MLCConcatenationLayer::concatenate".to_string(),
                        message: format!(
                            "Input {} has size {} at dimension {}, expected {} \
                             (shapes must match on non-concatenation axes)",
                            i, s, dim, ref_s
                        ),
                    });
                }
            }
            // Validate data length matches shape
            let expected_len: usize = shape.iter().product();
            if inputs[i].len() != expected_len {
                return Err(PhiMlError::ShapeMismatch {
                    operation: "MLCConcatenationLayer::concatenate".to_string(),
                    message: format!(
                        "Input {} data length {} doesn't match shape {:?} (expected {})",
                        i, inputs[i].len(), shape, expected_len
                    ),
                });
            }
        }

        // Compute output shape
        let mut output_shape = shapes[0].clone();
        let concat_size: usize = shapes.iter().map(|s| s[axis]).sum();
        output_shape[axis] = concat_size;

        let output_len: usize = output_shape.iter().product();
        let mut output = vec![0.0f64; output_len];

        // Compute strides for the output shape
        let outer_size: usize = output_shape[..axis].iter().product();
        let inner_size: usize = output_shape[axis + 1..].iter().product();

        let mut offset = 0;
        for (input_data, shape) in inputs.iter().zip(shapes.iter()) {
            let axis_size = shape[axis];
            for outer in 0..outer_size {
                for a in 0..axis_size {
                    for inner in 0..inner_size {
                        let src_idx = outer * axis_size * inner_size
                            + a * inner_size
                            + inner;
                        let dst_idx = outer * concat_size * inner_size
                            + (offset + a) * inner_size
                            + inner;
                        output[dst_idx] = input_data[src_idx];
                    }
                }
            }
            offset += axis_size;
        }

        Ok((output, output_shape))
    }
}

/// Splits a tensor into equal parts along a specified axis.
///
/// The axis size must be evenly divisible by the number of splits.
pub struct MLCSplitLayer;

impl MLCSplitLayer {
    /// Split an input tensor into `num_splits` equal parts along `axis`.
    ///
    /// # Arguments
    /// * `input` - Flat tensor data
    /// * `shape` - Shape of the input tensor
    /// * `axis` - The axis along which to split
    /// * `num_splits` - Number of equal parts to produce
    ///
    /// # Returns
    /// A vector of (data, shape) tuples for each split piece.
    ///
    /// # Errors
    /// - `Config` if axis size is not divisible by num_splits
    /// - `Config` if axis is out of bounds
    pub fn split(
        input: &[f64],
        shape: &[usize],
        axis: usize,
        num_splits: usize,
    ) -> Result<Vec<(Vec<f64>, Vec<usize>)>, PhiMlError> {
        if shape.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLCSplitLayer::split".to_string(),
                message: "Shape must have at least one dimension".to_string(),
            });
        }
        if axis >= shape.len() {
            return Err(PhiMlError::Config {
                operation: "MLCSplitLayer::split".to_string(),
                message: format!(
                    "axis {} is out of bounds for tensor with {} dimensions",
                    axis, shape.len()
                ),
            });
        }
        if num_splits == 0 {
            return Err(PhiMlError::Config {
                operation: "MLCSplitLayer::split".to_string(),
                message: "num_splits must be greater than 0".to_string(),
            });
        }

        let axis_size = shape[axis];
        if axis_size % num_splits != 0 {
            return Err(PhiMlError::Config {
                operation: "MLCSplitLayer::split".to_string(),
                message: format!(
                    "Axis size {} is not divisible by num_splits {}",
                    axis_size, num_splits
                ),
            });
        }

        let expected_len: usize = shape.iter().product();
        if input.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCSplitLayer::split".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(), shape, expected_len
                ),
            });
        }

        let split_size = axis_size / num_splits;
        let outer_size: usize = shape[..axis].iter().product();
        let inner_size: usize = shape[axis + 1..].iter().product();

        let mut split_shape = shape.to_vec();
        split_shape[axis] = split_size;
        let split_len: usize = split_shape.iter().product();

        let mut results = Vec::with_capacity(num_splits);
        for s in 0..num_splits {
            let mut piece = vec![0.0f64; split_len];
            for outer in 0..outer_size {
                for a in 0..split_size {
                    for inner in 0..inner_size {
                        let src_idx = outer * axis_size * inner_size
                            + (s * split_size + a) * inner_size
                            + inner;
                        let dst_idx = outer * split_size * inner_size
                            + a * inner_size
                            + inner;
                        piece[dst_idx] = input[src_idx];
                    }
                }
            }
            results.push((piece, split_shape.clone()));
        }

        Ok(results)
    }
}

/// Extracts a contiguous sub-tensor from an input tensor.
pub struct MLCSliceLayer;

impl MLCSliceLayer {
    /// Extract a sub-tensor given start indices and lengths along each dimension.
    ///
    /// # Arguments
    /// * `input` - Flat tensor data
    /// * `shape` - Shape of the input tensor
    /// * `starts` - Start index for each dimension
    /// * `lengths` - Length to extract along each dimension
    ///
    /// # Returns
    /// A tuple of (output_data, output_shape).
    ///
    /// # Errors
    /// - `Config` if starts/lengths don't match the number of dimensions
    /// - `Config` if any slice range exceeds the dimension bounds
    pub fn slice(
        input: &[f64],
        shape: &[usize],
        starts: &[usize],
        lengths: &[usize],
    ) -> Result<(Vec<f64>, Vec<usize>), PhiMlError> {
        let ndim = shape.len();
        if starts.len() != ndim || lengths.len() != ndim {
            return Err(PhiMlError::Config {
                operation: "MLCSliceLayer::slice".to_string(),
                message: format!(
                    "starts (len {}) and lengths (len {}) must match shape dimensions ({})",
                    starts.len(), lengths.len(), ndim
                ),
            });
        }

        for d in 0..ndim {
            if starts[d] + lengths[d] > shape[d] {
                return Err(PhiMlError::Config {
                    operation: "MLCSliceLayer::slice".to_string(),
                    message: format!(
                        "Slice range [{}..{}] exceeds dimension {} size {}",
                        starts[d], starts[d] + lengths[d], d, shape[d]
                    ),
                });
            }
            if lengths[d] == 0 {
                return Err(PhiMlError::Config {
                    operation: "MLCSliceLayer::slice".to_string(),
                    message: format!(
                        "Slice length must be > 0 for dimension {}", d
                    ),
                });
            }
        }

        let expected_len: usize = shape.iter().product();
        if input.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCSliceLayer::slice".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(), shape, expected_len
                ),
            });
        }

        let output_shape: Vec<usize> = lengths.to_vec();
        let output_len: usize = output_shape.iter().product();
        let mut output = vec![0.0f64; output_len];

        // Compute input strides (row-major)
        let mut input_strides = vec![1usize; ndim];
        for d in (0..ndim - 1).rev() {
            input_strides[d] = input_strides[d + 1] * shape[d + 1];
        }

        // Compute output strides (row-major)
        let mut output_strides = vec![1usize; ndim];
        for d in (0..ndim - 1).rev() {
            output_strides[d] = output_strides[d + 1] * lengths[d + 1];
        }

        // Iterate over all output positions
        for out_flat in 0..output_len {
            // Convert flat output index to multi-dimensional index
            let mut remaining = out_flat;
            let mut src_flat = 0;
            for d in 0..ndim {
                let coord = remaining / output_strides[d];
                remaining %= output_strides[d];
                src_flat += (starts[d] + coord) * input_strides[d];
            }
            output[out_flat] = input[src_flat];
        }

        Ok((output, output_shape))
    }
}

/// Gathers elements from a tensor along a specified axis at given indices.
pub struct MLCGatherLayer;

impl MLCGatherLayer {
    /// Gather elements along `axis` at the specified `indices`.
    ///
    /// # Arguments
    /// * `input` - Flat tensor data
    /// * `shape` - Shape of the input tensor
    /// * `axis` - The axis along which to gather
    /// * `indices` - Indices to gather along the axis
    ///
    /// # Returns
    /// A tuple of (output_data, output_shape) where the axis dimension
    /// equals the number of indices.
    ///
    /// # Errors
    /// - `Config` if axis is out of bounds
    /// - `Config` if any index is out of bounds for the axis
    pub fn gather(
        input: &[f64],
        shape: &[usize],
        axis: usize,
        indices: &[usize],
    ) -> Result<(Vec<f64>, Vec<usize>), PhiMlError> {
        if shape.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLCGatherLayer::gather".to_string(),
                message: "Shape must have at least one dimension".to_string(),
            });
        }
        if axis >= shape.len() {
            return Err(PhiMlError::Config {
                operation: "MLCGatherLayer::gather".to_string(),
                message: format!(
                    "axis {} is out of bounds for tensor with {} dimensions",
                    axis, shape.len()
                ),
            });
        }
        if indices.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLCGatherLayer::gather".to_string(),
                message: "indices must not be empty".to_string(),
            });
        }

        let axis_size = shape[axis];
        for (i, &idx) in indices.iter().enumerate() {
            if idx >= axis_size {
                return Err(PhiMlError::Config {
                    operation: "MLCGatherLayer::gather".to_string(),
                    message: format!(
                        "Index {} at position {} is out of bounds for axis size {}",
                        idx, i, axis_size
                    ),
                });
            }
        }

        let expected_len: usize = shape.iter().product();
        if input.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCGatherLayer::gather".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(), shape, expected_len
                ),
            });
        }

        let mut output_shape = shape.to_vec();
        output_shape[axis] = indices.len();

        let outer_size: usize = shape[..axis].iter().product();
        let inner_size: usize = shape[axis + 1..].iter().product();
        let num_indices = indices.len();

        let output_len: usize = output_shape.iter().product();
        let mut output = vec![0.0f64; output_len];

        for outer in 0..outer_size {
            for (gi, &idx) in indices.iter().enumerate() {
                for inner in 0..inner_size {
                    let src_idx = outer * axis_size * inner_size
                        + idx * inner_size
                        + inner;
                    let dst_idx = outer * num_indices * inner_size
                        + gi * inner_size
                        + inner;
                    output[dst_idx] = input[src_idx];
                }
            }
        }

        Ok((output, output_shape))
    }
}

/// Scatters updates into a tensor at specified indices along an axis.
pub struct MLCScatterLayer;

impl MLCScatterLayer {
    /// Scatter `updates` into `input` at `indices` along `axis`.
    ///
    /// Creates a copy of the input and writes update values at the
    /// specified index positions along the given axis.
    ///
    /// # Arguments
    /// * `input` - Flat tensor data (destination base)
    /// * `shape` - Shape of the input tensor
    /// * `axis` - The axis along which to scatter
    /// * `indices` - Indices where updates should be placed
    /// * `updates` - Values to scatter into the tensor
    ///
    /// # Returns
    /// A new tensor (same shape as input) with updates scattered in.
    ///
    /// # Errors
    /// - `Config` if axis is out of bounds
    /// - `Config` if any index is out of bounds
    /// - `ShapeMismatch` if updates length doesn't match expected size
    pub fn scatter(
        input: &[f64],
        shape: &[usize],
        axis: usize,
        indices: &[usize],
        updates: &[f64],
    ) -> Result<Vec<f64>, PhiMlError> {
        if shape.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLCScatterLayer::scatter".to_string(),
                message: "Shape must have at least one dimension".to_string(),
            });
        }
        if axis >= shape.len() {
            return Err(PhiMlError::Config {
                operation: "MLCScatterLayer::scatter".to_string(),
                message: format!(
                    "axis {} is out of bounds for tensor with {} dimensions",
                    axis, shape.len()
                ),
            });
        }
        if indices.is_empty() {
            return Err(PhiMlError::Config {
                operation: "MLCScatterLayer::scatter".to_string(),
                message: "indices must not be empty".to_string(),
            });
        }

        let axis_size = shape[axis];
        for (i, &idx) in indices.iter().enumerate() {
            if idx >= axis_size {
                return Err(PhiMlError::Config {
                    operation: "MLCScatterLayer::scatter".to_string(),
                    message: format!(
                        "Index {} at position {} is out of bounds for axis size {}",
                        idx, i, axis_size
                    ),
                });
            }
        }

        let expected_len: usize = shape.iter().product();
        if input.len() != expected_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCScatterLayer::scatter".to_string(),
                message: format!(
                    "Input length {} doesn't match shape {:?} (expected {})",
                    input.len(), shape, expected_len
                ),
            });
        }

        let outer_size: usize = shape[..axis].iter().product();
        let inner_size: usize = shape[axis + 1..].iter().product();
        let num_indices = indices.len();

        // Updates should have shape: [...outer_dims, num_indices, ...inner_dims]
        let expected_updates_len = outer_size * num_indices * inner_size;
        if updates.len() != expected_updates_len {
            return Err(PhiMlError::ShapeMismatch {
                operation: "MLCScatterLayer::scatter".to_string(),
                message: format!(
                    "Updates length {} doesn't match expected size {} \
                     (outer={}, num_indices={}, inner={})",
                    updates.len(), expected_updates_len,
                    outer_size, num_indices, inner_size
                ),
            });
        }

        let mut output = input.to_vec();

        for outer in 0..outer_size {
            for (ui, &idx) in indices.iter().enumerate() {
                for inner in 0..inner_size {
                    let dst_idx = outer * axis_size * inner_size
                        + idx * inner_size
                        + inner;
                    let src_idx = outer * num_indices * inner_size
                        + ui * inner_size
                        + inner;
                    output[dst_idx] = updates[src_idx];
                }
            }
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ─── Concatenation Tests ────────────────────────────────────────────

    #[test]
    fn test_concatenate_axis_0() {
        // Two 2x3 tensors concatenated along axis 0 -> 4x3
        let a = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let b = vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let shapes = vec![vec![2, 3], vec![2, 3]];

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &[&a, &b], &shapes, 0,
        ).unwrap();

        assert_eq!(out_shape, vec![4, 3]);
        assert_eq!(output, vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0,
            7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ]);
    }

    #[test]
    fn test_concatenate_axis_1() {
        // Two 2x2 tensors concatenated along axis 1 -> 2x4
        let a = vec![1.0, 2.0, 3.0, 4.0];
        let b = vec![5.0, 6.0, 7.0, 8.0];
        let shapes = vec![vec![2, 2], vec![2, 2]];

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &[&a, &b], &shapes, 1,
        ).unwrap();

        assert_eq!(out_shape, vec![2, 4]);
        assert_eq!(output, vec![1.0, 2.0, 5.0, 6.0, 3.0, 4.0, 7.0, 8.0]);
    }

    #[test]
    fn test_concatenate_three_tensors() {
        // Three 1x2 tensors concatenated along axis 0 -> 3x2
        let a = vec![1.0, 2.0];
        let b = vec![3.0, 4.0];
        let c = vec![5.0, 6.0];
        let shapes = vec![vec![1, 2], vec![1, 2], vec![1, 2]];

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &[&a, &b, &c], &shapes, 0,
        ).unwrap();

        assert_eq!(out_shape, vec![3, 2]);
        assert_eq!(output, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn test_concatenate_shape_mismatch_error() {
        // 2x3 and 2x4 cannot be concatenated along axis 0
        let a = vec![1.0; 6];
        let b = vec![1.0; 8];
        let shapes = vec![vec![2, 3], vec![2, 4]];

        let result = MLCConcatenationLayer::concatenate(&[&a, &b], &shapes, 0);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { .. } => {}
            other => panic!("Expected ShapeMismatch, got {:?}", other),
        }
    }

    #[test]
    fn test_concatenate_axis_out_of_bounds() {
        let a = vec![1.0; 6];
        let shapes = vec![vec![2, 3]];

        let result = MLCConcatenationLayer::concatenate(&[&a], &shapes, 2);
        assert!(result.is_err());
    }

    #[test]
    fn test_concatenate_empty_inputs() {
        let result = MLCConcatenationLayer::concatenate(&[], &[], 0);
        assert!(result.is_err());
    }

    // ─── Split Tests ────────────────────────────────────────────────────

    #[test]
    fn test_split_axis_0() {
        // 4x3 tensor split into 2 along axis 0 -> two 2x3 tensors
        let input = vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0,
            7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        let shape = vec![4, 3];

        let result = MLCSplitLayer::split(&input, &shape, 0, 2).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].1, vec![2, 3]);
        assert_eq!(result[1].1, vec![2, 3]);
        assert_eq!(result[0].0, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(result[1].0, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    }

    #[test]
    fn test_split_axis_1() {
        // 2x4 tensor split into 2 along axis 1 -> two 2x2 tensors
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let shape = vec![2, 4];

        let result = MLCSplitLayer::split(&input, &shape, 1, 2).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].1, vec![2, 2]);
        assert_eq!(result[1].1, vec![2, 2]);
        assert_eq!(result[0].0, vec![1.0, 2.0, 5.0, 6.0]);
        assert_eq!(result[1].0, vec![3.0, 4.0, 7.0, 8.0]);
    }

    #[test]
    fn test_split_non_divisible_error() {
        let input = vec![1.0; 6];
        let shape = vec![2, 3];

        let result = MLCSplitLayer::split(&input, &shape, 1, 2);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::Config { message, .. } => {
                assert!(message.contains("not divisible"));
            }
            other => panic!("Expected Config error, got {:?}", other),
        }
    }

    #[test]
    fn test_split_then_concatenate_roundtrip() {
        // Split then concat should produce the original
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let shape = vec![4, 3];

        let splits = MLCSplitLayer::split(&input, &shape, 0, 2).unwrap();
        let split_refs: Vec<&[f64]> = splits.iter().map(|(d, _)| d.as_slice()).collect();
        let split_shapes: Vec<Vec<usize>> = splits.iter().map(|(_, s)| s.clone()).collect();

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &split_refs, &split_shapes, 0,
        ).unwrap();

        assert_eq!(out_shape, shape);
        assert_eq!(output, input);
    }

    // ─── Slice Tests ────────────────────────────────────────────────────

    #[test]
    fn test_slice_2d() {
        // 3x4 tensor, slice [1..3, 1..3] -> 2x2
        #[rustfmt::skip]
        let input = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
        ];
        let shape = vec![3, 4];

        let (output, out_shape) = MLCSliceLayer::slice(
            &input, &shape, &[1, 1], &[2, 2],
        ).unwrap();

        assert_eq!(out_shape, vec![2, 2]);
        assert_eq!(output, vec![6.0, 7.0, 10.0, 11.0]);
    }

    #[test]
    fn test_slice_full_tensor() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let shape = vec![2, 3];

        let (output, out_shape) = MLCSliceLayer::slice(
            &input, &shape, &[0, 0], &[2, 3],
        ).unwrap();

        assert_eq!(out_shape, vec![2, 3]);
        assert_eq!(output, input);
    }

    #[test]
    fn test_slice_out_of_bounds_error() {
        let input = vec![1.0; 6];
        let shape = vec![2, 3];

        let result = MLCSliceLayer::slice(&input, &shape, &[1, 2], &[2, 2]);
        assert!(result.is_err());
    }

    #[test]
    fn test_slice_3d() {
        // 2x2x3 tensor, slice [0..1, 1..2, 0..2] -> 1x1x2
        let input = vec![
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0,
            7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        let shape = vec![2, 2, 3];

        let (output, out_shape) = MLCSliceLayer::slice(
            &input, &shape, &[0, 1, 0], &[1, 1, 2],
        ).unwrap();

        assert_eq!(out_shape, vec![1, 1, 2]);
        // shape[2,2,3]: strides = [6, 3, 1]
        // start [0,1,0]: element at (0,1,0)=4.0, (0,1,1)=5.0
        assert_eq!(output, vec![4.0, 5.0]);
    }

    // ─── Gather Tests ───────────────────────────────────────────────────

    #[test]
    fn test_gather_axis_0() {
        // 3x2 tensor, gather indices [2, 0] along axis 0 -> 2x2
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let shape = vec![3, 2];

        let (output, out_shape) = MLCGatherLayer::gather(
            &input, &shape, 0, &[2, 0],
        ).unwrap();

        assert_eq!(out_shape, vec![2, 2]);
        assert_eq!(output, vec![5.0, 6.0, 1.0, 2.0]);
    }

    #[test]
    fn test_gather_axis_1() {
        // 2x4 tensor, gather indices [1, 3] along axis 1 -> 2x2
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let shape = vec![2, 4];

        let (output, out_shape) = MLCGatherLayer::gather(
            &input, &shape, 1, &[1, 3],
        ).unwrap();

        assert_eq!(out_shape, vec![2, 2]);
        assert_eq!(output, vec![2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn test_gather_index_out_of_bounds() {
        let input = vec![1.0; 6];
        let shape = vec![2, 3];

        let result = MLCGatherLayer::gather(&input, &shape, 0, &[5]);
        assert!(result.is_err());
    }

    #[test]
    fn test_gather_duplicate_indices() {
        // Gathering the same index multiple times is valid
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let shape = vec![3, 2];

        let (output, out_shape) = MLCGatherLayer::gather(
            &input, &shape, 0, &[1, 1, 1],
        ).unwrap();

        assert_eq!(out_shape, vec![3, 2]);
        assert_eq!(output, vec![3.0, 4.0, 3.0, 4.0, 3.0, 4.0]);
    }

    // ─── Scatter Tests ──────────────────────────────────────────────────

    #[test]
    fn test_scatter_axis_0() {
        // 3x2 tensor, scatter updates at indices [0, 2] along axis 0
        let input = vec![0.0; 6];
        let shape = vec![3, 2];
        let updates = vec![1.0, 2.0, 5.0, 6.0]; // 2 indices * 2 inner

        let output = MLCScatterLayer::scatter(
            &input, &shape, 0, &[0, 2], &updates,
        ).unwrap();

        assert_eq!(output, vec![1.0, 2.0, 0.0, 0.0, 5.0, 6.0]);
    }

    #[test]
    fn test_scatter_axis_1() {
        // 2x4 tensor, scatter updates at indices [1, 3] along axis 1
        let input = vec![0.0; 8];
        let shape = vec![2, 4];
        let updates = vec![10.0, 20.0, 30.0, 40.0]; // 2 outer * 2 indices

        let output = MLCScatterLayer::scatter(
            &input, &shape, 1, &[1, 3], &updates,
        ).unwrap();

        // Row 0: [0, 10, 0, 20], Row 1: [0, 30, 0, 40]
        assert_eq!(output, vec![0.0, 10.0, 0.0, 20.0, 0.0, 30.0, 0.0, 40.0]);
    }

    #[test]
    fn test_scatter_overwrites_existing() {
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let shape = vec![3, 2];
        let updates = vec![99.0, 88.0]; // 1 index * 2 inner

        let output = MLCScatterLayer::scatter(
            &input, &shape, 0, &[1], &updates,
        ).unwrap();

        assert_eq!(output, vec![1.0, 2.0, 99.0, 88.0, 5.0, 6.0]);
    }

    #[test]
    fn test_scatter_index_out_of_bounds() {
        let input = vec![1.0; 6];
        let shape = vec![2, 3];
        let updates = vec![1.0; 3];

        let result = MLCScatterLayer::scatter(&input, &shape, 0, &[5], &updates);
        assert!(result.is_err());
    }

    #[test]
    fn test_scatter_updates_length_mismatch() {
        let input = vec![1.0; 6];
        let shape = vec![2, 3];
        let updates = vec![1.0, 2.0]; // wrong length

        let result = MLCScatterLayer::scatter(&input, &shape, 0, &[0], &updates);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::ShapeMismatch { .. } => {}
            other => panic!("Expected ShapeMismatch, got {:?}", other),
        }
    }

    // ─── 3D Tensor Tests ────────────────────────────────────────────────

    #[test]
    fn test_concatenate_3d_axis_1() {
        // Two 2x1x3 tensors concatenated along axis 1 -> 2x2x3
        let a = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let b = vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let shapes = vec![vec![2, 1, 3], vec![2, 1, 3]];

        let (output, out_shape) = MLCConcatenationLayer::concatenate(
            &[&a, &b], &shapes, 1,
        ).unwrap();

        assert_eq!(out_shape, vec![2, 2, 3]);
        assert_eq!(output, vec![
            1.0, 2.0, 3.0, 7.0, 8.0, 9.0,
            4.0, 5.0, 6.0, 10.0, 11.0, 12.0,
        ]);
    }

    #[test]
    fn test_split_3d_axis_2() {
        // 2x2x4 tensor split into 2 along axis 2 -> two 2x2x2 tensors
        let input = vec![
            1.0, 2.0, 3.0, 4.0,
            5.0, 6.0, 7.0, 8.0,
            9.0, 10.0, 11.0, 12.0,
            13.0, 14.0, 15.0, 16.0,
        ];
        let shape = vec![2, 2, 4];

        let result = MLCSplitLayer::split(&input, &shape, 2, 2).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].1, vec![2, 2, 2]);
        assert_eq!(result[1].1, vec![2, 2, 2]);
        assert_eq!(result[0].0, vec![1.0, 2.0, 5.0, 6.0, 9.0, 10.0, 13.0, 14.0]);
        assert_eq!(result[1].0, vec![3.0, 4.0, 7.0, 8.0, 11.0, 12.0, 15.0, 16.0]);
    }

    #[test]
    fn test_gather_scatter_roundtrip() {
        // Gather then scatter back should restore original values at those indices
        let input = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let shape = vec![3, 2];
        let indices = vec![0, 2];

        let (gathered, _) = MLCGatherLayer::gather(&input, &shape, 0, &indices).unwrap();
        // gathered = [1.0, 2.0, 5.0, 6.0]

        let zeros = vec![0.0; 6];
        let output = MLCScatterLayer::scatter(&zeros, &shape, 0, &indices, &gathered).unwrap();

        assert_eq!(output, vec![1.0, 2.0, 0.0, 0.0, 5.0, 6.0]);
    }
}
