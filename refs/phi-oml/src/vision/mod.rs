//! Vision ML task models and request pipeline.
//!
//! This module provides:
//! - High-level vision task models (image classifier, object detector, style transfer)
//! - Vision request pipeline infrastructure (VNRequest, VNRequestHandler, VNObservation)
//! - Detection requests (face, body pose, text, barcode, segmentation, tracking)
//! - Feature extraction (ImageFeaturePrint)

pub mod types;
pub mod task;
pub mod pipeline;
pub mod feature_print;

pub use types::{BoundingBox, FaceLandmarkSet, LandmarkPoint};
pub use task::{
    AugmentationOptions, ImageClassificationMetrics, ImageClassifierConfig, MLImageClassifier,
    Detection, MLObjectDetector, ObjectDetectorConfig, iou, non_maximum_suppression,
    MLStyleTransfer, StyleTransferConfig,
};
pub use pipeline::{
    BarcodeSymbology, ImageTensor, ObservationPayload, QualityLevel, RecognitionLevel,
    VNObservation, VNRequest, VNRequestHandler,
};
pub use feature_print::ImageFeaturePrint;
