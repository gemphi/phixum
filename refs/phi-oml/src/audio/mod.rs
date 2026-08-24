//! Audio, activity, and pose classification task models.
//!
//! This module provides:
//! - `MLSoundClassifier` — audio segment classification via mel-spectrogram features
//! - `MLActivityClassifier` — time-series sensor data classification (accelerometer/gyroscope)
//! - `MLHandPoseClassifier` — hand pose classification from landmark positions
//! - `MLActionClassifier` — body pose sequence action classification
//! - `MLHandActionClassifier` — hand gesture sequence classification
//! - `AudioFeaturePrint` — pre-trained audio feature extraction

pub mod sound_classifier;
pub mod activity_classifier;
pub mod hand_pose_classifier;
pub mod action_classifier;
pub mod hand_action_classifier;
pub mod feature_print;

pub use sound_classifier::{MLSoundClassifier, SoundClassifierConfig};
pub use activity_classifier::{MLActivityClassifier, ActivityClassifierConfig};
pub use hand_pose_classifier::{MLHandPoseClassifier, HAND_LANDMARK_COUNT};
pub use action_classifier::MLActionClassifier;
pub use hand_action_classifier::{MLHandActionClassifier, HAND_FRAME_DIM};
pub use feature_print::{AudioFeaturePrint, AudioEmbedding};
