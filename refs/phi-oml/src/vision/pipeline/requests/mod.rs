//! Vision request implementations for image analysis.
//!
//! Each module provides one or more concrete request types implementing the
//! [`VNRequest`](super::VNRequest) trait. Requests are executed via a
//! [`VNRequestHandler`](super::VNRequestHandler) and produce
//! [`VNObservation`](super::VNObservation) results.

pub mod barcode;
pub mod classification;
pub mod face;
pub mod feature_print;
pub mod optical_flow;
pub mod pose;
pub mod rectangle;
pub mod saliency;
pub mod segmentation;
pub mod text;
pub mod tracking;

pub use barcode::VNDetectBarcodesRequest;
pub use classification::VNClassifyImageRequest;
pub use face::{VNDetectFaceLandmarksRequest, VNDetectFaceRectanglesRequest};
pub use feature_print::VNGenerateImageFeaturePrintRequest;
pub use optical_flow::{VNGenerateOpticalFlowRequest, VNTrackOpticalFlowRequest};
pub use pose::{
    VNDetectHumanBodyPose3DRequest, VNDetectHumanBodyPoseRequest, VNDetectHumanHandPoseRequest,
};
pub use rectangle::VNDetectRectanglesRequest;
pub use saliency::VNGenerateAttentionBasedSaliencyImageRequest;
pub use segmentation::{
    VNGenerateForegroundInstanceMaskRequest, VNGeneratePersonSegmentationRequest,
};
pub use text::{VNDetectTextRectanglesRequest, VNRecognizeTextRequest};
pub use tracking::{VNTrackObjectRequest, VNTrackRectangleRequest};
