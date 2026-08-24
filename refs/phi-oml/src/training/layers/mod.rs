//! Extended MLCompute neural network layers.
//!
//! This module provides additional layer types beyond the core layers in
//! `training::layer`, including pooling, padding, upsampling, tensor manipulation,
//! attention, normalization, and loss layers.

pub mod attention;
pub mod gram_matrix;
pub mod normalization;
pub mod padding;
pub mod pooling;
pub mod selection;
pub mod tensor_ops;
pub mod upsample;
pub mod yolo_loss;

pub use attention::{MLCMultiheadAttentionConfig, MLCMultiheadAttentionLayer};
pub use gram_matrix::MLCGramMatrixLayer;
pub use normalization::{MLCGroupNormalizationLayer, MLCInstanceNormalizationLayer};
pub use padding::{MLCPaddingLayer, PaddingMode};
pub use pooling::{MLCPoolingDescriptor, MLCPoolingLayer, PoolingType};
pub use selection::{ComparisonOp, MLCComparisonLayer, MLCSelectionLayer};
pub use tensor_ops::{
    MLCConcatenationLayer, MLCGatherLayer, MLCScatterLayer, MLCSliceLayer, MLCSplitLayer,
};
pub use upsample::{MLCUpsampleLayer, UpsampleMode};
pub use yolo_loss::{MLCYOLOLossConfig, MLCYOLOLossLayer};
