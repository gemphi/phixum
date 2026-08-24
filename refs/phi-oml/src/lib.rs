//! # phi-ml
//!
//! Platform-agnostic ML/spatial-computing framework featuring the PhiFly active-vision
//! resonance engine, VeeNux symbolic spatial planner, and Quantum Semantic Engine.
//!
//! This crate replaces all Apple-proprietary dependencies (CoreML, MLCompute, Metal)
//! with portable Rust equivalents (wgpu/WGSL, ONNX Runtime, pure-Rust training primitives).
//!
//! ## Feature Flags
//!
//! - `gpu` (default) — wgpu-based GPU compute backend for resonance kernel dispatch
//! - `quantum` (default) — Quantum Semantic Engine for superposition search
//! - `training` — Portable training graph with autograd and optimizers
//! - `onnx` — ONNX model loading and inference
//!
//! ## Default Feature Exports
//!
//! With default features enabled (`gpu` + `quantum`), the crate exports:
//! - [`PhiFlyEngine`] — Active-vision resonance engine (always available)
//! - [`VeenixEngine`] — Symbolic spatial planner (always available)
//! - [`QuantumSemanticEngine`] — Quantum superposition search (requires `quantum` feature)
//! - [`ComputeBackend`] — GPU compute abstraction (requires `gpu` feature)

// ─── Core modules (always compiled) ─────────────────────────────────────────

pub mod error;
pub mod prelude;

// PhiFly engine — active-vision resonance architecture (always available)
pub mod phifly;

// VeeNux engine — symbolic spatial planner (always available)
#[path = "veenux/mod.rs"]
pub mod veenux;

// Architect Loop — VeeNux↔PhiFly feedback mechanism (always available)
pub mod architect;

// CoreMlPrimitives — unified container bundling all phi-ml primitives (always available)
pub mod primitives;

// Serialization — versioned binary and JSON formats (always available)
pub mod serialization;

// Inference Pipeline — platform-agnostic model inference types (always available)
pub mod inference;

// ─── Feature-gated modules ──────────────────────────────────────────────────

// GPU compute backend — wgpu-based resonance kernel dispatch
#[cfg(any(feature = "gpu", feature = "compute"))]
pub mod compute;

// ONNX model loading and inference
// #[cfg(feature = "onnx")]
// pub mod model;

// Portable training graph with autograd and optimizers
#[cfg(feature = "training")]
pub mod training;

// Quantum Semantic Engine — superposition search
#[cfg(feature = "quantum")] // "qse"
pub mod quantum;

// Benchmarks — transformer vs PhiFly comparison
#[cfg(feature = "benchmarks")]
pub mod benchmarks;

// ─── Task-specific ML domain modules ────────────────────────────────────────

// Tabular ML — columnar data tables, classifiers, and regressors
#[cfg(feature = "tabular")]
pub mod tabular;

// Vision — image/video task models and request pipeline
#[cfg(feature = "vision")]
pub mod vision;

// NLP — text classification, word tagging, embeddings, gazetteer
#[cfg(feature = "nlp")]
pub mod nlp;

// Audio — sound, activity, and pose classification
#[cfg(feature = "audio")]
pub mod audio;

// Recommender — collaborative filtering recommendation engine
#[cfg(feature = "recommender")]
pub mod recommender;

// Pipeline — composable Transformer/Estimator infrastructure
#[cfg(any(feature = "tabular", feature = "vision", feature = "audio"))]
pub mod pipeline;

// ─── Public re-exports ──────────────────────────────────────────────────────

pub use error::PhiMlError;
pub use inference::{MLFeatureValue, MLModel, MLModelState, MLPrediction, MLPredictionOptions};

#[cfg(feature = "gpu")]
pub use compute::ComputeBackend;

#[cfg(any(feature = "gpu", feature = "compute"))]
pub use compute::ComputeDevice;

#[cfg(feature = "quantum")] // qnt
pub use quantum::QuantumSemanticEngine;

// Tabular ML re-exports
#[cfg(feature = "tabular")]
pub use tabular::{
    ClassificationMetrics, ClassifierTask, MLBoostedTreeClassifier, MLClassifier,
    MLDataTable, MLDecisionTreeClassifier, MLLogisticRegressionClassifier,
    MLRandomForestClassifier, MLBoostedTreeRegressor, MLDecisionTreeRegressor,
    MLLinearRegressor, MLRandomForestRegressor, MLRegressor, RegressionMetrics,
    RegressorTask, Column, ColumnType, ColumnValue,
};

// Vision ML re-exports
#[cfg(feature = "vision")]
pub use vision::{
    BoundingBox, LandmarkPoint, FaceLandmarkSet,
    MLImageClassifier, ImageClassifierConfig, AugmentationOptions,
    MLObjectDetector, ObjectDetectorConfig, Detection,
    MLStyleTransfer, StyleTransferConfig,
    VNRequest, VNRequestHandler, VNObservation, ObservationPayload,
    BarcodeSymbology, RecognitionLevel, QualityLevel,
    ImageFeaturePrint,
};

// NLP re-exports
#[cfg(feature = "nlp")]
pub use nlp::{MLTextClassifier, MLWordTagger, MLWordEmbedding, MLGazetteer};

// Audio re-exports
#[cfg(feature = "audio")]
pub use audio::{
    MLSoundClassifier, SoundClassifierConfig,
    MLActivityClassifier, ActivityClassifierConfig,
    MLHandPoseClassifier, MLActionClassifier, MLHandActionClassifier,
    AudioFeaturePrint,
};

// Recommender re-exports
#[cfg(feature = "recommender")]
pub use recommender::{MLRecommender, RecommenderConfig};

// Pipeline re-exports
#[cfg(any(feature = "tabular", feature = "vision", feature = "audio"))]
pub use pipeline::{
    TransformerProtocol, EstimatorProtocol, Adaptor,
    AugmentationPipeline, AugmentTransform,
};
