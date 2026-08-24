//! Vision request pipeline infrastructure.
//!
//! Provides the request-based image analysis pipeline matching Apple's Vision
//! framework pattern. Multiple analysis requests can be composed and executed
//! against images through a unified execution model.
//!
//! # Architecture
//!
//! - [`VNRequest`] — Trait for all Vision analysis requests
//! - [`VNRequestHandler`] — Executor that processes requests against an image
//! - [`VNObservation`] — Result type containing confidence, UUID, and typed payload
//! - [`ObservationPayload`] — Enum of observation-specific data variants
//!
//! # Example
//!
//! ```ignore
//! use phi_oml::vision::pipeline::{VNRequestHandler, VNRequest};
//!
//! let image = Tensor::zeros(vec![3, 224, 224]).unwrap();
//! let handler = VNRequestHandler::new(image).unwrap();
//! // Execute requests against the handler...
//! ```

pub mod video;
pub mod requests;

use std::collections::HashMap;

use crate::error::PhiMlError;
use crate::vision::types::{BoundingBox, FaceLandmarkSet, LandmarkPoint};

pub use video::VNVideoProcessor;
pub use requests::{
    VNDetectBarcodesRequest, VNDetectRectanglesRequest,
    VNDetectTextRectanglesRequest, VNRecognizeTextRequest,
    VNDetectFaceRectanglesRequest, VNDetectFaceLandmarksRequest,
    VNDetectHumanBodyPoseRequest, VNDetectHumanHandPoseRequest,
    VNDetectHumanBodyPose3DRequest,
    VNGeneratePersonSegmentationRequest, VNGenerateForegroundInstanceMaskRequest,
    VNGenerateAttentionBasedSaliencyImageRequest,
    VNClassifyImageRequest, VNGenerateImageFeaturePrintRequest,
    VNTrackObjectRequest, VNTrackRectangleRequest,
};

// ─── Image Tensor ───────────────────────────────────────────────────────────

/// Lightweight image tensor for the vision pipeline.
///
/// Holds image pixel data as `f32` values with shape metadata. This avoids
/// a hard dependency on the `training` feature-gated Tensor type while
/// providing the same shape-validation semantics needed by the pipeline.
#[derive(Debug, Clone)]
pub struct ImageTensor {
    /// Flat f32 pixel data in row-major order.
    data: Vec<f32>,
    /// Shape dimensions (e.g., [channels, height, width] or [height, width, channels]).
    shape: Vec<usize>,
}

impl ImageTensor {
    /// Create a new image tensor with the given data and shape.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InvalidDimensions` if the product of shape dimensions
    /// does not match the data length.
    pub fn new(data: Vec<f32>, shape: Vec<usize>) -> Result<Self, PhiMlError> {
        let expected_len: usize = shape.iter().product();
        if expected_len != data.len() {
            return Err(PhiMlError::InvalidDimensions {
                operation: "ImageTensor::new".to_string(),
                message: format!(
                    "Shape {:?} expects {} elements but got {}",
                    shape, expected_len, data.len()
                ),
            });
        }
        Ok(Self { data, shape })
    }

    /// Create an image tensor filled with zeros.
    pub fn zeros(shape: Vec<usize>) -> Self {
        let len: usize = shape.iter().product();
        Self {
            data: vec![0.0; len],
            shape,
        }
    }

    /// Returns the shape of this image tensor.
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Returns the raw pixel data.
    pub fn data(&self) -> &[f32] {
        &self.data
    }
}

// ─── Observation Types ──────────────────────────────────────────────────────

/// Base observation result from Vision requests.
///
/// Each observation carries a confidence score in [0.0, 1.0], a unique
/// identifier, and a typed payload containing the observation-specific data.
#[derive(Debug, Clone)]
pub struct VNObservation {
    /// Confidence score in the range [0.0, 1.0].
    pub confidence: f32,
    /// Unique identifier for this observation.
    pub uuid: u64,
    /// Typed payload containing observation-specific data.
    pub payload: ObservationPayload,
}

/// Typed payload for different observation types.
///
/// Each variant corresponds to a specific Vision request result type,
/// carrying the data relevant to that analysis operation.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ObservationPayload {
    /// Detected face bounding box from `VNDetectFaceRectanglesRequest`.
    FaceRectangle(BoundingBox),

    /// Detected facial landmarks from `VNDetectFaceLandmarksRequest`.
    FaceLandmarks {
        /// The set of facial landmark regions (eyes, nose, mouth, jawline).
        landmarks: FaceLandmarkSet,
    },

    /// Detected body pose joints from `VNDetectHumanBodyPoseRequest`.
    BodyPose {
        /// Map of joint names to 2D landmark positions.
        joints: HashMap<String, LandmarkPoint>,
    },

    /// Detected hand pose landmarks from `VNDetectHumanHandPoseRequest`.
    HandPose {
        /// 21 landmark points representing hand joint positions.
        landmarks: Vec<LandmarkPoint>,
    },

    /// Detected 3D body pose joints from `VNDetectHumanBodyPose3DRequest`.
    BodyPose3D {
        /// Map of joint names to 3D landmark positions.
        joints: HashMap<String, LandmarkPoint>,
    },

    /// Recognized text from `VNRecognizeTextRequest`.
    RecognizedText {
        /// The recognized text string.
        text: String,
        /// Bounding box of the text region.
        bounding_box: BoundingBox,
    },

    /// Detected barcode from `VNDetectBarcodesRequest`.
    Barcode {
        /// The decoded barcode payload string.
        payload: String,
        /// The barcode symbology type.
        symbology: BarcodeSymbology,
        /// Bounding box of the barcode region.
        bounding_box: BoundingBox,
    },

    /// Detected rectangle from `VNDetectRectanglesRequest`.
    Rectangle {
        /// Four corner points of the detected rectangle.
        corners: [LandmarkPoint; 4],
    },

    /// Detected text region from `VNDetectTextRectanglesRequest`.
    TextRectangle {
        /// Bounding box of the text block.
        bounding_box: BoundingBox,
    },

    /// Person segmentation mask from `VNGeneratePersonSegmentationRequest`.
    PersonSegmentation {
        /// Segmentation mask tensor with pixel values 0.0 (background) or 1.0 (person).
        mask: ImageTensor,
    },

    /// Foreground instance masks from `VNGenerateForegroundInstanceMaskRequest`.
    ForegroundInstanceMask {
        /// Per-instance segmentation masks.
        masks: Vec<ImageTensor>,
    },

    /// Saliency heat map from `VNGenerateAttentionBasedSaliencyImageRequest`.
    SaliencyMap {
        /// Heat map tensor with values in [0.0, 1.0] indicating visual attention.
        heat_map: ImageTensor,
    },

    /// Optical flow field from `VNGenerateOpticalFlowRequest`.
    OpticalFlow {
        /// Flow field tensor of shape [height, width, 2] with per-pixel (dx, dy) vectors.
        flow_field: ImageTensor,
    },

    /// Image classification result from `VNClassifyImageRequest`.
    ImageClassification {
        /// Predicted class label.
        label: String,
    },

    /// Feature print embedding from `VNGenerateImageFeaturePrintRequest`.
    FeaturePrint {
        /// Fixed-length embedding vector.
        embedding: ImageTensor,
    },

    /// Tracked object from `VNTrackObjectRequest`.
    TrackedObject {
        /// Updated bounding box of the tracked object.
        bounding_box: BoundingBox,
        /// Whether tracking has been lost.
        is_lost: bool,
    },

    /// Tracked rectangle from `VNTrackRectangleRequest`.
    TrackedRectangle {
        /// Updated four corner points of the tracked rectangle.
        corners: [LandmarkPoint; 4],
        /// Whether tracking has been lost.
        is_lost: bool,
    },
}

// ─── Supporting Enums ───────────────────────────────────────────────────────

/// Barcode symbology types supported by `VNDetectBarcodesRequest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarcodeSymbology {
    /// QR code.
    QR,
    /// EAN-13 barcode.
    EAN13,
    /// Code 128 barcode.
    Code128,
    /// Data Matrix code.
    DataMatrix,
}

/// Recognition level for text recognition requests.
///
/// Controls the speed/accuracy tradeoff for OCR operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecognitionLevel {
    /// Optimized for speed with lower accuracy.
    Fast,
    /// Optimized for quality with higher accuracy.
    Accurate,
}

/// Quality level for segmentation and processing requests.
///
/// Controls the speed/quality tradeoff for mask generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QualityLevel {
    /// Fastest processing with lower quality output.
    Fast,
    /// Balanced speed and quality.
    Balanced,
    /// Highest quality output with slower processing.
    Accurate,
}

// ─── VNRequest Trait ────────────────────────────────────────────────────────

/// Trait for all Vision analysis requests.
///
/// Each request type implements this trait to define how it processes an image
/// through the `VNRequestHandler` and stores its observation results.
pub trait VNRequest {
    /// Execute this request against the given handler's image.
    ///
    /// Populates the request's internal observation results on success.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError` if the request cannot be executed (e.g., invalid
    /// image dimensions or incompatible input).
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError>;

    /// Returns the observations produced by the most recent execution.
    ///
    /// Returns an empty slice if the request has not been executed or if
    /// no observations were detected.
    fn results(&self) -> &[VNObservation];
}

// ─── VNRequestHandler ───────────────────────────────────────────────────────

/// Executor that processes `VNRequest` instances against an image.
///
/// The handler holds an image tensor and validates that it has non-zero
/// dimensions before allowing requests to execute against it.
///
/// # Example
///
/// ```ignore
/// let image = ImageTensor::new(vec![0.0; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
/// let handler = VNRequestHandler::new(image).unwrap();
/// handler.perform(&mut [&mut my_request]).unwrap();
/// ```
#[derive(Debug)]
pub struct VNRequestHandler {
    /// The image tensor to analyze.
    image: ImageTensor,
}

impl VNRequestHandler {
    /// Create a new request handler with the given image tensor.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::InvalidDimensions` if the image tensor has any
    /// dimension equal to zero.
    pub fn new(image: ImageTensor) -> Result<Self, PhiMlError> {
        if image.shape().iter().any(|&d| d == 0) {
            return Err(PhiMlError::InvalidDimensions {
                operation: "VNRequestHandler::new".to_string(),
                message: "Image tensor has zero dimensions".to_string(),
            });
        }
        Ok(Self { image })
    }

    /// Returns a reference to the image tensor held by this handler.
    pub fn image(&self) -> &ImageTensor {
        &self.image
    }

    /// Execute multiple requests against this handler's image.
    ///
    /// Each request is executed independently against the same image.
    /// If any request fails, execution stops and the error is returned.
    ///
    /// # Errors
    ///
    /// Returns the first `PhiMlError` encountered during request execution.
    pub fn perform(&self, requests: &mut [&mut dyn VNRequest]) -> Result<(), PhiMlError> {
        for request in requests.iter_mut() {
            request.execute(self)?;
        }
        Ok(())
    }
}

// ─── UUID Generation ────────────────────────────────────────────────────────

/// Simple atomic counter for generating unique observation IDs.
///
/// Uses a monotonically increasing counter for lightweight unique identification
/// without requiring the full `uuid` crate overhead for internal observations.
static OBSERVATION_COUNTER: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

/// Generate a new unique observation ID.
pub fn next_observation_id() -> u64 {
    OBSERVATION_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal test request that produces a single observation.
    struct MockRequest {
        observations: Vec<VNObservation>,
    }

    impl MockRequest {
        fn new() -> Self {
            Self {
                observations: Vec::new(),
            }
        }
    }

    impl VNRequest for MockRequest {
        fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
            let shape = handler.image().shape();
            self.observations.push(VNObservation {
                confidence: 0.95,
                uuid: next_observation_id(),
                payload: ObservationPayload::ImageClassification {
                    label: format!("test_{}x{}", shape[0], shape.get(1).unwrap_or(&0)),
                },
            });
            Ok(())
        }

        fn results(&self) -> &[VNObservation] {
            &self.observations
        }
    }

    /// A request that always fails.
    struct FailingRequest;

    impl VNRequest for FailingRequest {
        fn execute(&mut self, _handler: &VNRequestHandler) -> Result<(), PhiMlError> {
            Err(PhiMlError::Runtime {
                operation: "FailingRequest::execute".to_string(),
                cause: "intentional test failure".to_string(),
            })
        }

        fn results(&self) -> &[VNObservation] {
            &[]
        }
    }

    #[test]
    fn test_handler_creation_valid_image() {
        let image = ImageTensor::new(vec![0.0; 3 * 64 * 64], vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image);
        assert!(handler.is_ok());
    }

    #[test]
    fn test_handler_creation_zero_dimension_error() {
        // Create an image tensor with a zero dimension
        let image = ImageTensor::zeros(vec![3, 0, 64]);
        let handler = VNRequestHandler::new(image);
        assert!(handler.is_err());
        let err = handler.unwrap_err();
        match err {
            PhiMlError::InvalidDimensions { operation, message } => {
                assert_eq!(operation, "VNRequestHandler::new");
                assert!(message.contains("zero"));
            }
            _ => panic!("Expected InvalidDimensions error, got: {:?}", err),
        }
    }

    #[test]
    fn test_handler_creation_single_pixel() {
        let image = ImageTensor::new(vec![0.5; 3], vec![3, 1, 1]).unwrap();
        let handler = VNRequestHandler::new(image);
        assert!(handler.is_ok());
    }

    #[test]
    fn test_handler_image_accessor() {
        let data = vec![1.0, 2.0, 3.0, 4.0];
        let image = ImageTensor::new(data.clone(), vec![2, 2]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        assert_eq!(handler.image().shape(), &[2, 2]);
    }

    #[test]
    fn test_request_execution_basic() {
        let image = ImageTensor::new(vec![0.0; 3 * 32 * 32], vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = MockRequest::new();
        assert!(request.results().is_empty());

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert_eq!(request.results().len(), 1);
        assert_eq!(request.results()[0].confidence, 0.95);
    }

    #[test]
    fn test_perform_multiple_requests() {
        let image = ImageTensor::new(vec![0.0; 3 * 16 * 16], vec![3, 16, 16]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut req1 = MockRequest::new();
        let mut req2 = MockRequest::new();

        let result = handler.perform(&mut [&mut req1, &mut req2]);
        assert!(result.is_ok());
        assert_eq!(req1.results().len(), 1);
        assert_eq!(req2.results().len(), 1);

        // Each request gets a unique UUID
        assert_ne!(req1.results()[0].uuid, req2.results()[0].uuid);
    }

    #[test]
    fn test_perform_stops_on_error() {
        let image = ImageTensor::new(vec![0.0; 4], vec![2, 2]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut req1 = MockRequest::new();
        let mut failing = FailingRequest;
        let mut req3 = MockRequest::new();

        let result = handler.perform(&mut [&mut req1, &mut failing, &mut req3]);
        assert!(result.is_err());

        // First request executed successfully
        assert_eq!(req1.results().len(), 1);
        // Third request was never executed
        assert_eq!(req3.results().len(), 0);
    }

    #[test]
    fn test_observation_payload_variants() {
        // Verify we can construct each payload variant
        let _face_rect = ObservationPayload::FaceRectangle(BoundingBox::new(0.5, 0.5, 0.3, 0.4));

        let _face_landmarks = ObservationPayload::FaceLandmarks {
            landmarks: FaceLandmarkSet {
                left_eye: vec![LandmarkPoint::new_2d(0.3, 0.4)],
                right_eye: vec![LandmarkPoint::new_2d(0.7, 0.4)],
                nose: vec![LandmarkPoint::new_2d(0.5, 0.5)],
                mouth: vec![LandmarkPoint::new_2d(0.5, 0.7)],
                jawline: vec![],
            },
        };

        let mut joints = HashMap::new();
        joints.insert("head".to_string(), LandmarkPoint::new_2d(0.5, 0.1));
        let _body_pose = ObservationPayload::BodyPose { joints };

        let _hand_pose = ObservationPayload::HandPose {
            landmarks: vec![LandmarkPoint::new_2d(0.5, 0.5); 21],
        };

        let _barcode = ObservationPayload::Barcode {
            payload: "https://example.com".to_string(),
            symbology: BarcodeSymbology::QR,
            bounding_box: BoundingBox::new(0.5, 0.5, 0.2, 0.2),
        };

        let _text = ObservationPayload::RecognizedText {
            text: "Hello".to_string(),
            bounding_box: BoundingBox::new(0.5, 0.5, 0.3, 0.1),
        };

        let _classification = ObservationPayload::ImageClassification {
            label: "cat".to_string(),
        };
    }

    #[test]
    fn test_barcode_symbology_equality() {
        assert_eq!(BarcodeSymbology::QR, BarcodeSymbology::QR);
        assert_ne!(BarcodeSymbology::QR, BarcodeSymbology::EAN13);
        assert_ne!(BarcodeSymbology::Code128, BarcodeSymbology::DataMatrix);
    }

    #[test]
    fn test_recognition_level_equality() {
        assert_eq!(RecognitionLevel::Fast, RecognitionLevel::Fast);
        assert_eq!(RecognitionLevel::Accurate, RecognitionLevel::Accurate);
        assert_ne!(RecognitionLevel::Fast, RecognitionLevel::Accurate);
    }

    #[test]
    fn test_quality_level_equality() {
        assert_eq!(QualityLevel::Fast, QualityLevel::Fast);
        assert_eq!(QualityLevel::Balanced, QualityLevel::Balanced);
        assert_eq!(QualityLevel::Accurate, QualityLevel::Accurate);
        assert_ne!(QualityLevel::Fast, QualityLevel::Balanced);
        assert_ne!(QualityLevel::Balanced, QualityLevel::Accurate);
    }

    #[test]
    fn test_observation_id_uniqueness() {
        let id1 = next_observation_id();
        let id2 = next_observation_id();
        let id3 = next_observation_id();
        assert_ne!(id1, id2);
        assert_ne!(id2, id3);
        assert!(id2 > id1);
        assert!(id3 > id2);
    }
}
