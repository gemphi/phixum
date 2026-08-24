//! High-level vision task models.
//!
//! This module provides turnkey vision ML models:
//! - [`MLImageClassifier`] — image classification using transfer learning from a feature extractor backbone
//! - [`MLObjectDetector`] — object detection with bounding boxes, confidence filtering, and NMS
//! - [`MLStyleTransfer`] — neural style transfer using Gram matrix style loss

pub mod image_classifier;
pub mod object_detector;
pub mod style_transfer;
#[cfg(feature = "gpu")]
pub mod gpu_style_transfer;

pub use image_classifier::{
    AugmentationOptions, ImageClassificationMetrics, ImageClassifierConfig, MLImageClassifier,
};
pub use object_detector::{
    Detection, MLObjectDetector, ObjectDetectorConfig, iou, non_maximum_suppression,
};
pub use style_transfer::{MLStyleTransfer, StyleTransferConfig};
#[cfg(feature = "gpu")]
pub use gpu_style_transfer::{GpuStyleTransfer, GPU_WIDTH, GPU_HEIGHT, MAX_STYLES};
