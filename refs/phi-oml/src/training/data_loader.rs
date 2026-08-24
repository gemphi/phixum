//! Data loading utilities for the CreateML-equivalent training pipeline.
//!
//! Provides the `DataLoader` trait for iterating over training data in batches,
//! and `InMemoryDataLoader` as a concrete implementation that holds all data in
//! memory with support for shuffling via Fisher-Yates algorithm.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use phi_oml::training::data_loader::{DataLoader, InMemoryDataLoader};
//! use phi_oml::training::Tensor;
//!
//! let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![3, 2]).unwrap();
//! let targets = Tensor::new(vec![0.0, 1.0, 0.0], vec![3, 1]).unwrap();
//!
//! let mut loader = InMemoryDataLoader::new(inputs, targets, 2).unwrap();
//!
//! while let Some(batch) = loader.next_batch() {
//!     println!("Batch inputs shape: {:?}", batch.inputs.shape());
//!     println!("Batch targets shape: {:?}", batch.targets.shape());
//! }
//!
//! loader.reset(true); // shuffle and restart
//! ```

use crate::error::PhiMlError;
use super::tensor::Tensor;

// ─── Batch ──────────────────────────────────────────────────────────────────

/// A single batch of training data containing inputs and targets as Tensors.
///
/// The first dimension of each tensor corresponds to the batch dimension.
/// For example, if the full dataset has shape [N, D] and batch_size is B,
/// each batch will have inputs of shape [B, D] (or smaller for the last batch).
#[derive(Debug, Clone)]
pub struct Batch {
    /// Input tensor for this batch (first dim is batch size).
    pub inputs: Tensor,
    /// Target tensor for this batch (first dim is batch size).
    pub targets: Tensor,
}

// ─── DataLoader Trait ───────────────────────────────────────────────────────

/// Trait for iterating over training data in batches.
///
/// Implementations provide sequential access to batches of data, with support
/// for resetting (optionally with shuffling) to enable multi-epoch training.
pub trait DataLoader {
    /// Returns the total number of samples in the dataset.
    fn len(&self) -> usize;

    /// Returns `true` if the dataset contains no samples.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the next batch of data, or `None` if all batches have been consumed.
    ///
    /// Call `reset()` to start iterating from the beginning again.
    fn next_batch(&mut self) -> Option<Batch>;

    /// Resets the iterator to the beginning of the dataset.
    ///
    /// If `shuffle` is `true`, the sample order is randomized using Fisher-Yates
    /// algorithm before the next iteration begins.
    fn reset(&mut self, shuffle: bool);

    /// Returns the configured batch size.
    fn batch_size(&self) -> usize;
}

// ─── InMemoryDataLoader ─────────────────────────────────────────────────────

/// A data loader that holds all training data in memory.
///
/// Supports index-based batching and Fisher-Yates shuffle on reset for
/// randomized training order across epochs.
///
/// The inputs and targets tensors must have the same first dimension (number
/// of samples). Batches are sliced along this first dimension.
#[derive(Debug, Clone)]
pub struct InMemoryDataLoader {
    /// All input data as a tensor with shape [N, ...].
    inputs: Tensor,
    /// All target data as a tensor with shape [N, ...].
    targets: Tensor,
    /// Number of samples per batch.
    batch_size: usize,
    /// Current position in the index array.
    current_index: usize,
    /// Index permutation array (shuffled on reset).
    indices: Vec<usize>,
    /// Simple RNG state for Fisher-Yates shuffle.
    rng_state: u64,
}

impl InMemoryDataLoader {
    /// Create a new in-memory data loader.
    ///
    /// # Arguments
    ///
    /// * `inputs` - Input tensor with shape [N, ...] where N is the number of samples.
    /// * `targets` - Target tensor with shape [N, ...] where N must match inputs.
    /// * `batch_size` - Number of samples per batch (must be > 0).
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if:
    /// - `inputs` first dimension != `targets` first dimension
    /// - `batch_size == 0`
    /// - `inputs` is empty (first dimension is 0)
    pub fn new(
        inputs: Tensor,
        targets: Tensor,
        batch_size: usize,
    ) -> Result<Self, PhiMlError> {
        let n_inputs = inputs.shape().first().copied().unwrap_or(0);
        let n_targets = targets.shape().first().copied().unwrap_or(0);

        if n_inputs != n_targets {
            return Err(PhiMlError::Config {
                operation: "InMemoryDataLoader::new".to_string(),
                message: format!(
                    "inputs first dimension ({}) must equal targets first dimension ({})",
                    n_inputs, n_targets
                ),
            });
        }

        if batch_size == 0 {
            return Err(PhiMlError::Config {
                operation: "InMemoryDataLoader::new".to_string(),
                message: "batch_size must be greater than 0".to_string(),
            });
        }

        if n_inputs == 0 {
            return Err(PhiMlError::Config {
                operation: "InMemoryDataLoader::new".to_string(),
                message: "inputs must not be empty".to_string(),
            });
        }

        let indices: Vec<usize> = (0..n_inputs).collect();

        Ok(Self {
            inputs,
            targets,
            batch_size,
            current_index: 0,
            indices,
            rng_state: 42, // deterministic default seed
        })
    }

    /// Set the RNG seed for reproducible shuffling.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.rng_state = seed;
        self
    }

    /// Returns the total number of batches per epoch (ceiling division).
    pub fn num_batches(&self) -> usize {
        (self.indices.len() + self.batch_size - 1) / self.batch_size
    }

    /// Simple xorshift64 PRNG for Fisher-Yates shuffle.
    /// Avoids external dependency on `rand` crate.
    fn next_rng(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    /// Fisher-Yates shuffle of the indices array.
    ///
    /// Iterates from end to start, swapping each element with a random earlier element.
    fn shuffle_indices(&mut self) {
        let n = self.indices.len();
        for i in (1..n).rev() {
            let j = (self.next_rng() as usize) % (i + 1);
            self.indices.swap(i, j);
        }
    }

    /// Extract a sub-tensor by gathering rows at the given indices.
    ///
    /// Given a tensor of shape [N, D1, D2, ...], returns a tensor of shape
    /// [len(indices), D1, D2, ...] containing the rows at the specified indices.
    fn gather_rows(tensor: &Tensor, indices: &[usize]) -> Tensor {
        let shape = tensor.shape();
        let n = shape[0];
        let row_size: usize = if shape.len() > 1 {
            shape[1..].iter().product()
        } else {
            1
        };

        let data = tensor.data();
        let mut gathered = Vec::with_capacity(indices.len() * row_size);

        for &idx in indices {
            debug_assert!(idx < n, "Index {} out of bounds for tensor with {} rows", idx, n);
            let start = idx * row_size;
            let end = start + row_size;
            gathered.extend_from_slice(&data[start..end]);
        }

        let mut new_shape = shape.to_vec();
        new_shape[0] = indices.len();

        // This should not fail since we're constructing valid data
        Tensor::new(gathered, new_shape).expect("gather_rows produced invalid tensor")
    }
}

impl DataLoader for InMemoryDataLoader {
    fn len(&self) -> usize {
        self.inputs.shape()[0]
    }

    fn next_batch(&mut self) -> Option<Batch> {
        if self.current_index >= self.indices.len() {
            return None;
        }

        let end = (self.current_index + self.batch_size).min(self.indices.len());
        let batch_indices = &self.indices[self.current_index..end];

        let inputs = Self::gather_rows(&self.inputs, batch_indices);
        let targets = Self::gather_rows(&self.targets, batch_indices);

        self.current_index = end;

        Some(Batch { inputs, targets })
    }

    fn reset(&mut self, shuffle: bool) {
        self.current_index = 0;
        if shuffle {
            self.shuffle_indices();
        }
    }

    fn batch_size(&self) -> usize {
        self.batch_size
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid() {
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![3, 2]).unwrap();
        let targets = Tensor::new(vec![0.0, 1.0, 0.0], vec![3, 1]).unwrap();
        let loader = InMemoryDataLoader::new(inputs, targets, 2);
        assert!(loader.is_ok());
        let loader = loader.unwrap();
        assert_eq!(loader.len(), 3);
        assert_eq!(loader.batch_size(), 2);
    }

    #[test]
    fn test_new_mismatched_lengths() {
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]).unwrap();
        let targets = Tensor::new(vec![0.0], vec![1, 1]).unwrap();
        let result = InMemoryDataLoader::new(inputs, targets, 1);
        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("must equal"));
        }
    }

    #[test]
    fn test_new_zero_batch_size() {
        let inputs = Tensor::new(vec![1.0, 2.0], vec![1, 2]).unwrap();
        let targets = Tensor::new(vec![0.0], vec![1, 1]).unwrap();
        let result = InMemoryDataLoader::new(inputs, targets, 0);
        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("batch_size"));
        }
    }

    #[test]
    fn test_new_empty_inputs() {
        let inputs = Tensor::new(vec![], vec![0, 2]).unwrap();
        let targets = Tensor::new(vec![], vec![0, 1]).unwrap();
        let result = InMemoryDataLoader::new(inputs, targets, 1);
        assert!(result.is_err());
        if let Err(PhiMlError::Config { message, .. }) = result {
            assert!(message.contains("empty"));
        }
    }

    #[test]
    fn test_is_empty_false() {
        let inputs = Tensor::new(vec![1.0, 2.0], vec![1, 2]).unwrap();
        let targets = Tensor::new(vec![0.0], vec![1, 1]).unwrap();
        let loader = InMemoryDataLoader::new(inputs, targets, 1).unwrap();
        assert!(!loader.is_empty());
    }

    #[test]
    fn test_iterate_all_batches() {
        let inputs = Tensor::new(
            vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0],
            vec![5, 2],
        ).unwrap();
        let targets = Tensor::new(
            vec![10.0, 20.0, 30.0, 40.0, 50.0],
            vec![5, 1],
        ).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 2).unwrap();

        // First batch: 2 samples
        let batch1 = loader.next_batch().unwrap();
        assert_eq!(batch1.inputs.shape(), &[2, 2]);
        assert_eq!(batch1.targets.shape(), &[2, 1]);

        // Second batch: 2 samples
        let batch2 = loader.next_batch().unwrap();
        assert_eq!(batch2.inputs.shape(), &[2, 2]);
        assert_eq!(batch2.targets.shape(), &[2, 1]);

        // Third batch: 1 sample (remainder)
        let batch3 = loader.next_batch().unwrap();
        assert_eq!(batch3.inputs.shape(), &[1, 2]);
        assert_eq!(batch3.targets.shape(), &[1, 1]);

        // No more batches
        assert!(loader.next_batch().is_none());
    }

    #[test]
    fn test_num_batches() {
        let inputs = Tensor::new(vec![0.0; 14], vec![7, 2]).unwrap();
        let targets = Tensor::new(vec![0.0; 7], vec![7, 1]).unwrap();
        let loader = InMemoryDataLoader::new(inputs, targets, 3).unwrap();
        assert_eq!(loader.num_batches(), 3); // ceil(7/3) = 3
    }

    #[test]
    fn test_reset_without_shuffle() {
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![3, 2]).unwrap();
        let targets = Tensor::new(vec![10.0, 20.0, 30.0], vec![3, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 2).unwrap();

        // Consume all batches
        while loader.next_batch().is_some() {}

        // Reset without shuffle
        loader.reset(false);

        // Should get same order
        let batch = loader.next_batch().unwrap();
        assert_eq!(batch.inputs.data(), &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(batch.inputs.shape(), &[2, 2]);
    }

    #[test]
    fn test_reset_with_shuffle_changes_order() {
        let data: Vec<f32> = (0..40).map(|i| i as f32).collect();
        let inputs = Tensor::new(data, vec![20, 2]).unwrap();
        let targets = Tensor::new((0..20).map(|i| i as f32 * 10.0).collect(), vec![20, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 20).unwrap();

        // Get initial order
        let batch_before = loader.next_batch().unwrap();
        let data_before = batch_before.inputs.data().to_vec();

        // Reset with shuffle
        loader.reset(true);

        // Get shuffled order
        let batch_after = loader.next_batch().unwrap();
        let data_after = batch_after.inputs.data().to_vec();

        // With 20 elements, it's extremely unlikely the shuffle produces the same order
        assert_ne!(data_before, data_after);
    }

    #[test]
    fn test_shuffle_preserves_all_samples() {
        let input_data: Vec<f32> = (0..10).map(|i| i as f32).collect();
        let target_data: Vec<f32> = (0..10).map(|i| i as f32 * 2.0).collect();
        let inputs = Tensor::new(input_data.clone(), vec![10, 1]).unwrap();
        let targets = Tensor::new(target_data.clone(), vec![10, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 10).unwrap();

        // Shuffle and collect all samples
        loader.reset(true);
        let batch = loader.next_batch().unwrap();

        // Sort collected inputs to verify all samples are present
        let mut collected: Vec<f32> = batch.inputs.data().to_vec();
        collected.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(collected, input_data);

        // Verify targets correspond to correct inputs (each target = input * 2)
        let batch_inputs = batch.inputs.data();
        let batch_targets = batch.targets.data();
        for i in 0..10 {
            assert_eq!(batch_targets[i], batch_inputs[i] * 2.0);
        }
    }

    #[test]
    fn test_batch_size_larger_than_dataset() {
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]).unwrap();
        let targets = Tensor::new(vec![0.0, 1.0], vec![2, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 10).unwrap();

        // Single batch with all samples
        let batch = loader.next_batch().unwrap();
        assert_eq!(batch.inputs.shape(), &[2, 2]);

        // No more batches
        assert!(loader.next_batch().is_none());
    }

    #[test]
    fn test_batch_size_equals_dataset() {
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], vec![3, 2]).unwrap();
        let targets = Tensor::new(vec![0.0, 1.0, 0.0], vec![3, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 3).unwrap();

        let batch = loader.next_batch().unwrap();
        assert_eq!(batch.inputs.shape(), &[3, 2]);
        assert!(loader.next_batch().is_none());
    }

    #[test]
    fn test_single_sample_single_batch() {
        let inputs = Tensor::new(vec![42.0], vec![1, 1]).unwrap();
        let targets = Tensor::new(vec![1.0], vec![1, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 1).unwrap();

        let batch = loader.next_batch().unwrap();
        assert_eq!(batch.inputs.data(), &[42.0]);
        assert_eq!(batch.targets.data(), &[1.0]);
        assert!(loader.next_batch().is_none());
    }

    #[test]
    fn test_with_seed_reproducible() {
        let inputs = Tensor::new((0..20).map(|i| i as f32).collect(), vec![10, 2]).unwrap();
        let targets = Tensor::new(vec![0.0; 10], vec![10, 1]).unwrap();

        let mut loader1 =
            InMemoryDataLoader::new(inputs.clone(), targets.clone(), 10)
                .unwrap()
                .with_seed(123);
        loader1.reset(true);
        let batch1 = loader1.next_batch().unwrap();

        let mut loader2 =
            InMemoryDataLoader::new(inputs, targets, 10)
                .unwrap()
                .with_seed(123);
        loader2.reset(true);
        let batch2 = loader2.next_batch().unwrap();

        assert_eq!(batch1.inputs.data(), batch2.inputs.data());
    }

    #[test]
    fn test_multiple_epochs() {
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], vec![4, 2]).unwrap();
        let targets = Tensor::new(vec![0.0, 1.0, 0.0, 1.0], vec![4, 1]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 2).unwrap();

        // Epoch 1
        let mut epoch1_data = Vec::new();
        while let Some(batch) = loader.next_batch() {
            epoch1_data.extend_from_slice(batch.inputs.data());
        }
        assert_eq!(epoch1_data.len(), 8); // 4 samples * 2 features

        // Epoch 2 (no shuffle)
        loader.reset(false);
        let mut epoch2_data = Vec::new();
        while let Some(batch) = loader.next_batch() {
            epoch2_data.extend_from_slice(batch.inputs.data());
        }
        assert_eq!(epoch2_data.len(), 8);
        assert_eq!(epoch1_data, epoch2_data);
    }

    #[test]
    fn test_1d_tensors() {
        // Test with 1D tensors (each sample is a scalar)
        let inputs = Tensor::new(vec![1.0, 2.0, 3.0, 4.0, 5.0], vec![5]).unwrap();
        let targets = Tensor::new(vec![10.0, 20.0, 30.0, 40.0, 50.0], vec![5]).unwrap();
        let mut loader = InMemoryDataLoader::new(inputs, targets, 2).unwrap();

        let batch1 = loader.next_batch().unwrap();
        assert_eq!(batch1.inputs.shape(), &[2]);
        assert_eq!(batch1.inputs.data(), &[1.0, 2.0]);

        let batch2 = loader.next_batch().unwrap();
        assert_eq!(batch2.inputs.shape(), &[2]);
        assert_eq!(batch2.inputs.data(), &[3.0, 4.0]);

        let batch3 = loader.next_batch().unwrap();
        assert_eq!(batch3.inputs.shape(), &[1]);
        assert_eq!(batch3.inputs.data(), &[5.0]);

        assert!(loader.next_batch().is_none());
    }
}
