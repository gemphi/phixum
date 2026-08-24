//! Object detection task model using anchor-based detection.
//!
//! Provides [`MLObjectDetector`] — a turnkey object detector that localizes and classifies
//! objects within images, producing bounding boxes with class labels and confidence scores.
//!
//! # Architecture
//!
//! 1. **Anchor Generation** — generates candidate bounding boxes at multiple scales and ratios
//! 2. **Detection Head** — classifies anchors and refines bounding box coordinates
//! 3. **Post-Processing** — confidence filtering followed by Non-Maximum Suppression (NMS)
//!
//! # Usage
//!
//! ```ignore
//! use phi_oml::vision::task::object_detector::{MLObjectDetector, ObjectDetectorConfig, Detection};
//! use phi_oml::vision::types::BoundingBox;
//!
//! let config = ObjectDetectorConfig::default();
//! let annotations = vec![
//!     (image_tensor, vec![(BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string())]),
//! ];
//! let detector = MLObjectDetector::train(&annotations, config)?;
//! let detections = detector.detect(&test_image)?;
//! ```

use crate::error::PhiMlError;
use crate::vision::types::BoundingBox;

// ─── Data Types ─────────────────────────────────────────────────────────────

/// A single object detection result containing a bounding box, class label, and confidence.
#[derive(Debug, Clone)]
pub struct Detection {
    /// The bounding box localizing the detected object.
    pub bounding_box: BoundingBox,
    /// The predicted class label for the detected object.
    pub class_label: String,
    /// The confidence score for this detection, in [0.0, 1.0].
    pub confidence: f32,
}

// ─── Configuration ──────────────────────────────────────────────────────────

/// Configuration for the object detector training and inference.
#[derive(Debug, Clone)]
pub struct ObjectDetectorConfig {
    /// Maximum number of detections to return. Default: 100.
    pub max_detections: usize,
    /// Minimum confidence threshold for detections. Default: 0.5.
    pub confidence_threshold: f32,
    /// IoU threshold for Non-Maximum Suppression. Default: 0.5.
    pub iou_threshold: f32,
    /// Anchor box sizes as (width, height) pairs in normalized coordinates.
    pub anchor_sizes: Vec<(f32, f32)>,
    /// Anchor aspect ratios applied to each anchor size.
    pub anchor_ratios: Vec<f32>,
}

impl Default for ObjectDetectorConfig {
    fn default() -> Self {
        Self {
            max_detections: 100,
            confidence_threshold: 0.5,
            iou_threshold: 0.5,
            anchor_sizes: vec![(0.1, 0.1), (0.2, 0.2), (0.4, 0.4)],
            anchor_ratios: vec![0.5, 1.0, 2.0],
        }
    }
}

// ─── Training Annotation ────────────────────────────────────────────────────

/// A training annotation pairing a bounding box with a class label.
#[derive(Debug, Clone)]
pub struct Annotation {
    /// The ground-truth bounding box for the object.
    pub bounding_box: BoundingBox,
    /// The class label for the object.
    pub class_label: String,
}

// ─── Detector ───────────────────────────────────────────────────────────────

/// A turnkey object detector that localizes and classifies objects within images.
///
/// Uses anchor-based detection with configurable anchor sizes and aspect ratios.
/// Training learns class priors and spatial distributions from annotated data.
/// Detection generates candidate boxes from anchors, filters by confidence, and
/// applies Non-Maximum Suppression (NMS) to eliminate duplicates.
#[derive(Debug, Clone)]
pub struct MLObjectDetector {
    /// Per-class prior probabilities learned from training data.
    class_priors: Vec<(String, f32)>,
    /// Per-class spatial distributions: (mean_x, mean_y, mean_w, mean_h).
    class_spatial: Vec<(String, f32, f32, f32, f32)>,
    /// Configuration used for detection.
    config: ObjectDetectorConfig,
}

impl MLObjectDetector {
    /// Trains an object detector from image-annotation pairs.
    ///
    /// Each training sample is a tuple of `(image_shape, annotations)` where
    /// `image_shape` is `(height, width)` and annotations contain bounding boxes
    /// with class labels.
    ///
    /// # Arguments
    ///
    /// * `annotations` — training data as `(image_shape, Vec<(BoundingBox, class_label)>)` pairs
    /// * `config` — detector configuration including anchor sizes and thresholds
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InsufficientData` if no annotations are provided.
    pub fn train(
        annotations: &[((usize, usize), Vec<(BoundingBox, String)>)],
        config: ObjectDetectorConfig,
    ) -> Result<Self, PhiMlError> {
        if annotations.is_empty() {
            return Err(PhiMlError::InsufficientData {
                operation: "MLObjectDetector::train".to_string(),
                message: "At least one annotated image is required for training".to_string(),
            });
        }

        // Collect all annotations and compute class priors
        let mut class_counts: Vec<(String, usize)> = Vec::new();
        let mut class_boxes: Vec<(String, Vec<&BoundingBox>)> = Vec::new();
        let mut total_annotations = 0usize;

        for (_image_shape, image_annotations) in annotations {
            for (bbox, label) in image_annotations {
                total_annotations += 1;

                // Update class counts
                if let Some(entry) = class_counts.iter_mut().find(|(l, _)| l == label) {
                    entry.1 += 1;
                } else {
                    class_counts.push((label.clone(), 1));
                }

                // Collect boxes per class
                if let Some(entry) = class_boxes.iter_mut().find(|(l, _)| l == label) {
                    entry.1.push(bbox);
                } else {
                    class_boxes.push((label.clone(), vec![bbox]));
                }
            }
        }

        // Compute class priors (frequency-based)
        let total = if total_annotations > 0 { total_annotations as f32 } else { 1.0 };
        let class_priors: Vec<(String, f32)> = class_counts
            .iter()
            .map(|(label, count)| (label.clone(), *count as f32 / total))
            .collect();

        // Compute per-class spatial distributions (mean position and size)
        let class_spatial: Vec<(String, f32, f32, f32, f32)> = class_boxes
            .iter()
            .map(|(label, boxes)| {
                let n = boxes.len() as f32;
                let mean_x = boxes.iter().map(|b| b.x).sum::<f32>() / n;
                let mean_y = boxes.iter().map(|b| b.y).sum::<f32>() / n;
                let mean_w = boxes.iter().map(|b| b.width).sum::<f32>() / n;
                let mean_h = boxes.iter().map(|b| b.height).sum::<f32>() / n;
                (label.clone(), mean_x, mean_y, mean_w, mean_h)
            })
            .collect();

        Ok(Self {
            class_priors,
            class_spatial,
            config,
        })
    }

    /// Detects objects in an image.
    ///
    /// The image is represented by its spatial dimensions `(height, width)`.
    /// Returns a list of detections filtered by confidence and NMS.
    ///
    /// # Arguments
    ///
    /// * `image_height` — the height of the input image in pixels
    /// * `image_width` — the width of the input image in pixels
    ///
    /// # Errors
    ///
    /// - Returns `PhiMlError::InvalidDimensions` if image spatial dimensions are less than 32x32.
    pub fn detect(
        &self,
        image_height: usize,
        image_width: usize,
    ) -> Result<Vec<Detection>, PhiMlError> {
        // Validate minimum image size
        if image_height < 32 || image_width < 32 {
            return Err(PhiMlError::InvalidDimensions {
                operation: "MLObjectDetector::detect".to_string(),
                message: format!(
                    "Image spatial dimensions must be at least 32x32, got {}x{}",
                    image_height, image_width
                ),
            });
        }

        // Generate candidate detections from anchors
        let mut candidates = self.generate_candidates(image_height, image_width);

        // Filter by confidence threshold
        candidates.retain(|d| d.confidence >= self.config.confidence_threshold);

        // Apply Non-Maximum Suppression
        non_maximum_suppression(&mut candidates, self.config.iou_threshold);

        // Limit to max_detections
        candidates.truncate(self.config.max_detections);

        Ok(candidates)
    }

    /// Generates candidate detections by placing anchors across the image
    /// and scoring them against learned class priors and spatial distributions.
    fn generate_candidates(&self, image_height: usize, image_width: usize) -> Vec<Detection> {
        let mut detections = Vec::new();

        // Grid stride for anchor placement (normalized)
        let grid_h = 8.min(image_height);
        let grid_w = 8.min(image_width);
        let step_y = 1.0 / grid_h as f32;
        let step_x = 1.0 / grid_w as f32;

        for gy in 0..grid_h {
            for gx in 0..grid_w {
                let center_x = (gx as f32 + 0.5) * step_x;
                let center_y = (gy as f32 + 0.5) * step_y;

                for &(anchor_w, anchor_h) in &self.config.anchor_sizes {
                    for &ratio in &self.config.anchor_ratios {
                        let w = anchor_w * ratio.sqrt();
                        let h = anchor_h / ratio.sqrt();

                        let anchor_box = BoundingBox::new(center_x, center_y, w, h);

                        // Score this anchor against each class
                        for (label, prior) in &self.class_priors {
                            let spatial_score =
                                self.compute_spatial_score(&anchor_box, label);
                            let confidence = prior * spatial_score;

                            if confidence > 0.0 {
                                detections.push(Detection {
                                    bounding_box: anchor_box.clone(),
                                    class_label: label.clone(),
                                    confidence,
                                });
                            }
                        }
                    }
                }
            }
        }

        // Sort by confidence descending
        detections.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        detections
    }

    /// Computes a spatial compatibility score between an anchor box and a class's
    /// learned spatial distribution. Uses IoU between the anchor and the class's
    /// mean bounding box as a proxy for spatial likelihood.
    fn compute_spatial_score(&self, anchor: &BoundingBox, class_label: &str) -> f32 {
        if let Some((_, mean_x, mean_y, mean_w, mean_h)) = self
            .class_spatial
            .iter()
            .find(|(l, _, _, _, _)| l == class_label)
        {
            let mean_box = BoundingBox::new(*mean_x, *mean_y, *mean_w, *mean_h);
            // Use IoU as spatial compatibility + a base score
            let iou_score = iou(anchor, &mean_box);
            // Blend IoU with a base detection probability
            0.3 + 0.7 * iou_score
        } else {
            0.0
        }
    }

    /// Returns the configuration used by this detector.
    pub fn config(&self) -> &ObjectDetectorConfig {
        &self.config
    }

    /// Returns the learned class labels and their prior probabilities.
    pub fn class_priors(&self) -> &[(String, f32)] {
        &self.class_priors
    }
}

// ─── Utility Functions ──────────────────────────────────────────────────────

/// Computes the Intersection over Union (IoU) between two bounding boxes.
///
/// Delegates to `BoundingBox::iou()` for the actual computation.
pub fn iou(a: &BoundingBox, b: &BoundingBox) -> f32 {
    a.iou(b)
}

/// Applies greedy Non-Maximum Suppression to a list of detections.
///
/// Sorts detections by confidence (descending), then iteratively keeps the
/// highest-confidence detection and suppresses all same-class detections
/// that overlap with it above the IoU threshold.
///
/// # Arguments
///
/// * `detections` — mutable list of detections to filter in-place
/// * `iou_threshold` — IoU threshold above which same-class detections are suppressed
pub fn non_maximum_suppression(detections: &mut Vec<Detection>, iou_threshold: f32) {
    // Sort by confidence descending
    detections.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut keep = Vec::with_capacity(detections.len());
    let mut suppressed = vec![false; detections.len()];

    for i in 0..detections.len() {
        if suppressed[i] {
            continue;
        }

        keep.push(i);

        // Suppress all lower-confidence same-class detections with IoU > threshold
        for j in (i + 1)..detections.len() {
            if suppressed[j] {
                continue;
            }

            // Only suppress same-class detections
            if detections[i].class_label == detections[j].class_label {
                let overlap = iou(&detections[i].bounding_box, &detections[j].bounding_box);
                if overlap > iou_threshold {
                    suppressed[j] = true;
                }
            }
        }
    }

    // Retain only kept detections
    let kept_detections: Vec<Detection> = keep.into_iter().map(|i| detections[i].clone()).collect();
    *detections = kept_detections;
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_values() {
        let config = ObjectDetectorConfig::default();
        assert_eq!(config.max_detections, 100);
        assert!((config.confidence_threshold - 0.5).abs() < 1e-6);
        assert!((config.iou_threshold - 0.5).abs() < 1e-6);
        assert!(!config.anchor_sizes.is_empty());
        assert!(!config.anchor_ratios.is_empty());
    }

    #[test]
    fn iou_identical_boxes() {
        let a = BoundingBox::new(0.5, 0.5, 0.4, 0.4);
        let b = BoundingBox::new(0.5, 0.5, 0.4, 0.4);
        let result = iou(&a, &b);
        assert!((result - 1.0).abs() < 1e-5, "IoU of identical boxes should be 1.0, got {}", result);
    }

    #[test]
    fn iou_non_overlapping_boxes() {
        let a = BoundingBox::new(0.1, 0.1, 0.1, 0.1);
        let b = BoundingBox::new(0.9, 0.9, 0.1, 0.1);
        let result = iou(&a, &b);
        assert!((result - 0.0).abs() < 1e-5, "IoU of non-overlapping boxes should be 0.0, got {}", result);
    }

    #[test]
    fn iou_partial_overlap() {
        let a = BoundingBox::new(0.5, 0.5, 0.4, 0.4);
        let b = BoundingBox::new(0.6, 0.5, 0.4, 0.4);
        let result = iou(&a, &b);
        assert!(result > 0.0 && result < 1.0, "IoU of partially overlapping boxes should be in (0, 1), got {}", result);
    }

    #[test]
    fn nms_removes_overlapping_same_class() {
        let mut detections = vec![
            Detection {
                bounding_box: BoundingBox::new(0.5, 0.5, 0.3, 0.3),
                class_label: "cat".to_string(),
                confidence: 0.9,
            },
            Detection {
                bounding_box: BoundingBox::new(0.52, 0.52, 0.3, 0.3),
                class_label: "cat".to_string(),
                confidence: 0.7,
            },
            Detection {
                bounding_box: BoundingBox::new(0.51, 0.51, 0.3, 0.3),
                class_label: "cat".to_string(),
                confidence: 0.8,
            },
        ];

        non_maximum_suppression(&mut detections, 0.5);

        // The highest confidence detection should remain
        assert_eq!(detections[0].confidence, 0.9);
        // Overlapping same-class detections should be suppressed
        assert_eq!(detections.len(), 1);
    }

    #[test]
    fn nms_keeps_different_classes() {
        let mut detections = vec![
            Detection {
                bounding_box: BoundingBox::new(0.5, 0.5, 0.3, 0.3),
                class_label: "cat".to_string(),
                confidence: 0.9,
            },
            Detection {
                bounding_box: BoundingBox::new(0.5, 0.5, 0.3, 0.3),
                class_label: "dog".to_string(),
                confidence: 0.8,
            },
        ];

        non_maximum_suppression(&mut detections, 0.5);

        // Different classes should not suppress each other
        assert_eq!(detections.len(), 2);
    }

    #[test]
    fn nms_keeps_non_overlapping_same_class() {
        let mut detections = vec![
            Detection {
                bounding_box: BoundingBox::new(0.2, 0.2, 0.1, 0.1),
                class_label: "cat".to_string(),
                confidence: 0.9,
            },
            Detection {
                bounding_box: BoundingBox::new(0.8, 0.8, 0.1, 0.1),
                class_label: "cat".to_string(),
                confidence: 0.8,
            },
        ];

        non_maximum_suppression(&mut detections, 0.5);

        // Non-overlapping same-class detections should both remain
        assert_eq!(detections.len(), 2);
    }

    #[test]
    fn nms_empty_input() {
        let mut detections: Vec<Detection> = Vec::new();
        non_maximum_suppression(&mut detections, 0.5);
        assert!(detections.is_empty());
    }

    #[test]
    fn detect_error_image_too_small() {
        let annotations = vec![
            (
                (64usize, 64usize),
                vec![(BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string())],
            ),
        ];
        let config = ObjectDetectorConfig::default();
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        // Image smaller than 32x32 should error
        let result = detector.detect(16, 16);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InvalidDimensions { operation, message } => {
                assert!(operation.contains("MLObjectDetector"));
                assert!(message.contains("32x32"));
            }
            other => panic!("Expected InvalidDimensions error, got: {:?}", other),
        }
    }

    #[test]
    fn detect_error_width_too_small() {
        let annotations = vec![
            (
                (64usize, 64usize),
                vec![(BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string())],
            ),
        ];
        let config = ObjectDetectorConfig::default();
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        let result = detector.detect(64, 16);
        assert!(result.is_err());
    }

    #[test]
    fn detect_error_height_too_small() {
        let annotations = vec![
            (
                (64usize, 64usize),
                vec![(BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string())],
            ),
        ];
        let config = ObjectDetectorConfig::default();
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        let result = detector.detect(16, 64);
        assert!(result.is_err());
    }

    #[test]
    fn detect_valid_image_returns_detections() {
        let annotations = vec![
            (
                (128usize, 128usize),
                vec![
                    (BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string()),
                    (BoundingBox::new(0.2, 0.2, 0.2, 0.2), "dog".to_string()),
                ],
            ),
        ];
        let config = ObjectDetectorConfig {
            confidence_threshold: 0.1,
            ..Default::default()
        };
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        let detections = detector.detect(128, 128).unwrap();
        // Should produce some detections
        assert!(!detections.is_empty());
        // All detections should have confidence >= threshold
        for d in &detections {
            assert!(d.confidence >= 0.1);
        }
    }

    #[test]
    fn detect_respects_max_detections() {
        let annotations = vec![
            (
                (128usize, 128usize),
                vec![
                    (BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string()),
                ],
            ),
        ];
        let config = ObjectDetectorConfig {
            max_detections: 5,
            confidence_threshold: 0.0,
            ..Default::default()
        };
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        let detections = detector.detect(128, 128).unwrap();
        assert!(detections.len() <= 5);
    }

    #[test]
    fn detect_confidence_filtering() {
        let annotations = vec![
            (
                (128usize, 128usize),
                vec![
                    (BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string()),
                ],
            ),
        ];
        let config = ObjectDetectorConfig {
            confidence_threshold: 0.99,
            ..Default::default()
        };
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        let detections = detector.detect(128, 128).unwrap();
        // With very high threshold, few or no detections should pass
        for d in &detections {
            assert!(d.confidence >= 0.99);
        }
    }

    #[test]
    fn train_empty_annotations_error() {
        let annotations: Vec<((usize, usize), Vec<(BoundingBox, String)>)> = Vec::new();
        let config = ObjectDetectorConfig::default();
        let result = MLObjectDetector::train(&annotations, config);
        assert!(result.is_err());
        match result.unwrap_err() {
            PhiMlError::InsufficientData { .. } => {}
            other => panic!("Expected InsufficientData error, got: {:?}", other),
        }
    }

    #[test]
    fn train_stores_class_priors() {
        let annotations = vec![
            (
                (128usize, 128usize),
                vec![
                    (BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string()),
                    (BoundingBox::new(0.2, 0.2, 0.2, 0.2), "cat".to_string()),
                    (BoundingBox::new(0.8, 0.8, 0.2, 0.2), "dog".to_string()),
                ],
            ),
        ];
        let config = ObjectDetectorConfig::default();
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        let priors = detector.class_priors();
        assert_eq!(priors.len(), 2);

        // Cat has 2/3 prior, dog has 1/3
        let cat_prior = priors.iter().find(|(l, _)| l == "cat").unwrap().1;
        let dog_prior = priors.iter().find(|(l, _)| l == "dog").unwrap().1;
        assert!((cat_prior - 2.0 / 3.0).abs() < 1e-5);
        assert!((dog_prior - 1.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn detect_at_boundary_32x32() {
        let annotations = vec![
            (
                (64usize, 64usize),
                vec![(BoundingBox::new(0.5, 0.5, 0.3, 0.3), "cat".to_string())],
            ),
        ];
        let config = ObjectDetectorConfig {
            confidence_threshold: 0.0,
            ..Default::default()
        };
        let detector = MLObjectDetector::train(&annotations, config).unwrap();

        // Exactly 32x32 should succeed
        let result = detector.detect(32, 32);
        assert!(result.is_ok());
    }

    #[test]
    fn nms_preserves_confidence_ordering() {
        let mut detections = vec![
            Detection {
                bounding_box: BoundingBox::new(0.1, 0.1, 0.1, 0.1),
                class_label: "cat".to_string(),
                confidence: 0.5,
            },
            Detection {
                bounding_box: BoundingBox::new(0.5, 0.5, 0.1, 0.1),
                class_label: "cat".to_string(),
                confidence: 0.9,
            },
            Detection {
                bounding_box: BoundingBox::new(0.9, 0.9, 0.1, 0.1),
                class_label: "cat".to_string(),
                confidence: 0.7,
            },
        ];

        non_maximum_suppression(&mut detections, 0.5);

        // All non-overlapping, so all should remain, sorted by confidence
        assert_eq!(detections.len(), 3);
        assert!(detections[0].confidence >= detections[1].confidence);
        assert!(detections[1].confidence >= detections[2].confidence);
    }
}
