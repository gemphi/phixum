//! Barcode detection request.
//!
//! Provides [`VNDetectBarcodesRequest`] for detecting barcodes in images,
//! supporting QR, EAN-13, Code-128, and DataMatrix symbologies.

use crate::error::PhiMlError;
use crate::vision::pipeline::{
    next_observation_id, BarcodeSymbology, BoundingBox, ObservationPayload, VNObservation,
    VNRequest, VNRequestHandler,
};

#[cfg(test)]
use crate::vision::pipeline::ImageTensor;

// ─── VNDetectBarcodesRequest ────────────────────────────────────────────────

/// Detects barcodes in an image and returns observations containing the
/// decoded payload string, symbology type, and bounding box.
///
/// Supports the following barcode symbologies:
/// - [`BarcodeSymbology::QR`] — QR codes
/// - [`BarcodeSymbology::EAN13`] — EAN-13 barcodes
/// - [`BarcodeSymbology::Code128`] — Code 128 barcodes
/// - [`BarcodeSymbology::DataMatrix`] — Data Matrix codes
///
/// # Example
///
/// ```ignore
/// use phi_oml::vision::pipeline::{VNRequestHandler, ImageTensor};
/// use phi_oml::vision::pipeline::requests::VNDetectBarcodesRequest;
///
/// let image = ImageTensor::zeros(vec![3, 224, 224]);
/// let handler = VNRequestHandler::new(image).unwrap();
/// let mut request = VNDetectBarcodesRequest::new();
/// request.execute(&handler).unwrap();
/// let results = request.results();
/// ```
#[derive(Debug)]
pub struct VNDetectBarcodesRequest {
    /// Optional filter for specific symbologies. If empty, all symbologies are detected.
    symbologies: Vec<BarcodeSymbology>,
    /// Observations produced by the most recent execution.
    observations: Vec<VNObservation>,
}

impl VNDetectBarcodesRequest {
    /// Creates a new barcode detection request that detects all supported symbologies.
    pub fn new() -> Self {
        Self {
            symbologies: Vec::new(),
            observations: Vec::new(),
        }
    }

    /// Creates a new barcode detection request filtered to specific symbologies.
    ///
    /// Only barcodes matching one of the specified symbologies will be returned.
    pub fn with_symbologies(symbologies: Vec<BarcodeSymbology>) -> Self {
        Self {
            symbologies,
            observations: Vec::new(),
        }
    }

    /// Returns the configured symbology filter.
    ///
    /// An empty slice means all symbologies are accepted.
    pub fn symbologies(&self) -> &[BarcodeSymbology] {
        &self.symbologies
    }

    /// Returns `true` if the given symbology passes the filter.
    fn accepts_symbology(&self, symbology: &BarcodeSymbology) -> bool {
        self.symbologies.is_empty() || self.symbologies.contains(symbology)
    }
}

impl Default for VNDetectBarcodesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl VNRequest for VNDetectBarcodesRequest {
    /// Execute barcode detection against the handler's image.
    ///
    /// In this simplified implementation, the request simulates barcode
    /// detection by analyzing the image tensor for non-zero content.
    /// Returns an empty observation list when no barcodes are detected.
    fn execute(&mut self, handler: &VNRequestHandler) -> Result<(), PhiMlError> {
        self.observations.clear();

        let image = handler.image();
        let shape = image.shape();

        // Validate image has at least 2 spatial dimensions
        if shape.len() < 2 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "VNDetectBarcodesRequest::execute".to_string(),
                message: "Image must have at least 2 dimensions for barcode detection".to_string(),
            });
        }

        // Simplified detection: check for non-zero content.
        // In a real implementation this would run a barcode detection model.
        let data = image.data();
        let has_content = data.iter().any(|&v| v != 0.0);

        if !has_content {
            // No barcodes detected — return empty observation list without error
            return Ok(());
        }

        // Simulate a detected QR code if the symbology filter allows it.
        let simulated_symbology = BarcodeSymbology::QR;
        if self.accepts_symbology(&simulated_symbology) {
            self.observations.push(VNObservation {
                confidence: 0.95,
                uuid: next_observation_id(),
                payload: ObservationPayload::Barcode {
                    payload: "https://example.com".to_string(),
                    symbology: simulated_symbology,
                    bounding_box: BoundingBox::new(0.5, 0.5, 0.2, 0.2),
                },
            });
        }

        Ok(())
    }

    fn results(&self) -> &[VNObservation] {
        &self.observations
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_barcodes_no_content() {
        let image = ImageTensor::zeros(vec![3, 64, 64]);
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectBarcodesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert!(request.results().is_empty(), "Should return empty when no barcodes found");
    }

    #[test]
    fn test_detect_barcodes_with_content() {
        let mut data = vec![0.0f32; 3 * 64 * 64];
        data[500] = 1.0;
        let image = ImageTensor::new(data, vec![3, 64, 64]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectBarcodesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_ok());
        assert_eq!(request.results().len(), 1);

        let obs = &request.results()[0];
        assert!(obs.confidence > 0.0 && obs.confidence <= 1.0);
        match &obs.payload {
            ObservationPayload::Barcode {
                payload,
                symbology,
                bounding_box,
            } => {
                assert!(!payload.is_empty());
                assert_eq!(*symbology, BarcodeSymbology::QR);
                assert!(bounding_box.width > 0.0);
                assert!(bounding_box.height > 0.0);
            }
            _ => panic!("Expected Barcode payload"),
        }
    }

    #[test]
    fn test_detect_barcodes_with_symbology_filter_matching() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 0.5;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        // Filter to QR only — should match the simulated detection
        let mut request = VNDetectBarcodesRequest::with_symbologies(vec![BarcodeSymbology::QR]);
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_detect_barcodes_with_symbology_filter_non_matching() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 0.5;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        // Filter to EAN13 only — simulated detection is QR, so no results
        let mut request =
            VNDetectBarcodesRequest::with_symbologies(vec![BarcodeSymbology::EAN13]);
        request.execute(&handler).unwrap();
        assert!(request.results().is_empty());
    }

    #[test]
    fn test_detect_barcodes_multiple_symbology_filter() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[10] = 1.0;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();

        let mut request = VNDetectBarcodesRequest::with_symbologies(vec![
            BarcodeSymbology::EAN13,
            BarcodeSymbology::QR,
            BarcodeSymbology::Code128,
        ]);
        request.execute(&handler).unwrap();
        // QR is in the filter, so it should match
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_detect_barcodes_symbologies_accessor() {
        let request = VNDetectBarcodesRequest::new();
        assert!(request.symbologies().is_empty());

        let request = VNDetectBarcodesRequest::with_symbologies(vec![
            BarcodeSymbology::DataMatrix,
            BarcodeSymbology::Code128,
        ]);
        assert_eq!(request.symbologies().len(), 2);
        assert_eq!(request.symbologies()[0], BarcodeSymbology::DataMatrix);
        assert_eq!(request.symbologies()[1], BarcodeSymbology::Code128);
    }

    #[test]
    fn test_detect_barcodes_default() {
        let request = VNDetectBarcodesRequest::default();
        assert!(request.results().is_empty());
        assert!(request.symbologies().is_empty());
    }

    #[test]
    fn test_detect_barcodes_clears_previous_results() {
        let mut data = vec![0.0f32; 3 * 32 * 32];
        data[0] = 1.0;
        let image = ImageTensor::new(data, vec![3, 32, 32]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectBarcodesRequest::new();

        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);

        // Execute again — should clear and re-detect
        request.execute(&handler).unwrap();
        assert_eq!(request.results().len(), 1);
    }

    #[test]
    fn test_detect_barcodes_invalid_dimensions() {
        let image = ImageTensor::new(vec![1.0; 10], vec![10]).unwrap();
        let handler = VNRequestHandler::new(image).unwrap();
        let mut request = VNDetectBarcodesRequest::new();

        let result = request.execute(&handler);
        assert!(result.is_err());
    }
}
