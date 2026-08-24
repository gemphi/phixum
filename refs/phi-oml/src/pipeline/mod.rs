//! CreateMLComponents composable pipeline infrastructure.
//!
//! This module provides:
//! - [`TransformerProtocol`] — composable pipeline component that transforms input to output
//! - [`EstimatorProtocol`] — composable pipeline component that trains on data to produce a Transformer
//! - [`Pipeline`] — sequential transformer chaining with error propagation
//! - [`Adaptor`] — type conversion between pipeline stages
//! - [`PipelineError`] — error type with stage index and name context
//! - `AugmentationPipeline` — image/data augmentation transforms (gated behind `vision`, future task)

pub mod transformer;
pub mod estimator;
pub mod adaptor;
pub mod augmentation;

pub use transformer::TransformerProtocol;
pub use estimator::EstimatorProtocol;
pub use adaptor::Adaptor;
pub use augmentation::{AugmentTransform, AugmentTensor, AugmentationPipeline};

use std::any::Any;
use std::marker::PhantomData;

use crate::error::PhiMlError;

// ─── PipelineError ──────────────────────────────────────────────────────────

/// Error returned when a pipeline stage fails during execution.
///
/// Contains the index and name of the stage that failed, along with the
/// underlying [`PhiMlError`] source.
#[derive(Debug)]
pub struct PipelineError {
    /// Zero-based index of the stage that failed.
    pub stage_index: usize,
    /// Name of the stage that failed.
    pub stage_name: String,
    /// The underlying error from the failed stage.
    pub source: PhiMlError,
}

impl std::fmt::Display for PipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Pipeline failed at stage {} ('{}'): {}",
            self.stage_index, self.stage_name, self.source
        )
    }
}

impl std::error::Error for PipelineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

// ─── Type-erased pipeline stage ─────────────────────────────────────────────

/// Internal trait for type-erased pipeline stages enabling heterogeneous chaining.
trait PipelineStage {
    /// Apply this stage to a type-erased input, producing a type-erased output.
    fn apply(&self, input: Box<dyn Any>) -> Result<Box<dyn Any>, PhiMlError>;

    /// Returns the name of this stage for error reporting.
    fn stage_name(&self) -> &str;
}

/// Wrapper that adapts a named `TransformerProtocol` into a type-erased `PipelineStage`.
struct NamedStage<T> {
    transformer: T,
    name: String,
}

impl<T> PipelineStage for NamedStage<T>
where
    T: TransformerProtocol,
    T::Input: 'static,
    T::Output: 'static,
{
    fn apply(&self, input: Box<dyn Any>) -> Result<Box<dyn Any>, PhiMlError> {
        let typed_input = input.downcast::<T::Input>().map_err(|_| PhiMlError::Runtime {
            operation: format!("Pipeline stage '{}'", self.name),
            cause: "type mismatch: input type does not match expected stage input type".to_string(),
        })?;
        let output = self.transformer.transform(*typed_input)?;
        Ok(Box::new(output))
    }

    fn stage_name(&self) -> &str {
        &self.name
    }
}

// ─── Pipeline ───────────────────────────────────────────────────────────────

/// A sequential pipeline that chains multiple transformers, applying them
/// in order and propagating errors with stage context.
///
/// The pipeline uses type erasure internally to support heterogeneous stage
/// types. Type safety is enforced at build time through the
/// [`PipelineBuilder`] API.
///
/// # Examples
///
/// ```ignore
/// use phi_oml::pipeline::{Pipeline, Adaptor, TransformerProtocol};
///
/// struct DoubleTransformer;
/// impl TransformerProtocol for DoubleTransformer {
///     type Input = f64;
///     type Output = f64;
///     fn transform(&self, input: f64) -> Result<f64, PhiMlError> {
///         Ok(input * 2.0)
///     }
/// }
///
/// let pipeline: Pipeline<f64, f64> = Pipeline::builder()
///     .stage("double", DoubleTransformer)
///     .build();
///
/// assert_eq!(pipeline.execute(5.0).unwrap(), 10.0);
/// ```
pub struct Pipeline<I: 'static, O: 'static> {
    stages: Vec<Box<dyn PipelineStage>>,
    _phantom: PhantomData<(I, O)>,
}

impl<I: 'static, O: 'static> Pipeline<I, O> {
    /// Execute the pipeline on the given input, applying each stage sequentially.
    ///
    /// If any stage returns an error, execution halts immediately and a
    /// [`PipelineError`] is returned indicating which stage failed.
    ///
    /// # Errors
    ///
    /// Returns [`PipelineError`] if any stage fails, containing the stage
    /// index, stage name, and the underlying [`PhiMlError`].
    pub fn execute(&self, input: I) -> Result<O, PipelineError> {
        let mut current: Box<dyn Any> = Box::new(input);

        for (index, stage) in self.stages.iter().enumerate() {
            current = stage.apply(current).map_err(|source| PipelineError {
                stage_index: index,
                stage_name: stage.stage_name().to_string(),
                source,
            })?;
        }

        // Downcast the final output to the expected type O
        current
            .downcast::<O>()
            .map(|boxed| *boxed)
            .map_err(|_| PipelineError {
                stage_index: self.stages.len().saturating_sub(1),
                stage_name: self
                    .stages
                    .last()
                    .map(|s| s.stage_name().to_string())
                    .unwrap_or_else(|| "empty".to_string()),
                source: PhiMlError::Runtime {
                    operation: "Pipeline::execute".to_string(),
                    cause: "final stage output type does not match expected pipeline output type"
                        .to_string(),
                },
            })
    }

    /// Returns the number of stages in this pipeline.
    pub fn stage_count(&self) -> usize {
        self.stages.len()
    }
}

/// Create a new pipeline builder starting with input type `I`.
///
/// Use the builder to add stages, then call `.build()` to produce
/// the final [`Pipeline`].
///
/// # Examples
///
/// ```ignore
/// use phi_oml::pipeline::pipeline_builder;
///
/// let pipeline = pipeline_builder::<f64>()
///     .stage("double", DoubleTransformer)
///     .build();
/// ```
pub fn pipeline_builder<I: 'static>() -> PipelineBuilder<I, I> {
    PipelineBuilder {
        stages: Vec::new(),
        _phantom: PhantomData,
    }
}

// ─── PipelineBuilder ────────────────────────────────────────────────────────

/// Builder for constructing type-safe pipelines stage by stage.
///
/// The builder tracks the current "output type" at each step, ensuring
/// that each new stage's input type matches the previous stage's output type.
///
/// # Type Parameters
///
/// - `I` — the pipeline's overall input type (fixed at creation)
/// - `Current` — the current output type after the last added stage
pub struct PipelineBuilder<I: 'static, Current: 'static> {
    stages: Vec<Box<dyn PipelineStage>>,
    _phantom: PhantomData<(I, Current)>,
}

impl<I: 'static, Current: 'static> PipelineBuilder<I, Current> {
    /// Add a named transformer stage to the pipeline.
    ///
    /// The transformer's `Input` type must match the current pipeline output
    /// type (`Current`). After adding, the builder's current type becomes
    /// the transformer's `Output` type.
    pub fn stage<T>(mut self, name: impl Into<String>, transformer: T) -> PipelineBuilder<I, T::Output>
    where
        T: TransformerProtocol<Input = Current> + 'static,
        T::Output: 'static,
    {
        self.stages.push(Box::new(NamedStage {
            transformer,
            name: name.into(),
        }));
        PipelineBuilder {
            stages: self.stages,
            _phantom: PhantomData,
        }
    }

    /// Finalize the pipeline builder into a `Pipeline<I, Current>`.
    ///
    /// The pipeline's output type is whatever the last stage produces.
    pub fn build(self) -> Pipeline<I, Current> {
        Pipeline {
            stages: self.stages,
            _phantom: PhantomData,
        }
    }
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// A simple transformer that doubles its input.
    struct DoubleTransformer;

    impl TransformerProtocol for DoubleTransformer {
        type Input = f64;
        type Output = f64;

        fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
            Ok(input * 2.0)
        }
    }

    /// A transformer that adds a fixed offset.
    struct AddTransformer {
        offset: f64,
    }

    impl TransformerProtocol for AddTransformer {
        type Input = f64;
        type Output = f64;

        fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
            Ok(input + self.offset)
        }
    }

    /// A transformer that always fails.
    struct FailingTransformer;

    impl TransformerProtocol for FailingTransformer {
        type Input = f64;
        type Output = f64;

        fn transform(&self, _input: Self::Input) -> Result<Self::Output, PhiMlError> {
            Err(PhiMlError::Runtime {
                operation: "FailingTransformer".to_string(),
                cause: "intentional failure".to_string(),
            })
        }
    }

    #[test]
    fn single_stage_pipeline() {
        let pipeline = pipeline_builder::<f64>()
            .stage("double", DoubleTransformer)
            .build();

        assert_eq!(pipeline.execute(5.0).unwrap(), 10.0);
        assert_eq!(pipeline.stage_count(), 1);
    }

    #[test]
    fn multi_stage_pipeline() {
        let pipeline = pipeline_builder::<f64>()
            .stage("double", DoubleTransformer)
            .stage("add_three", AddTransformer { offset: 3.0 })
            .build();

        // 5.0 * 2.0 = 10.0, then 10.0 + 3.0 = 13.0
        assert_eq!(pipeline.execute(5.0).unwrap(), 13.0);
        assert_eq!(pipeline.stage_count(), 2);
    }

    #[test]
    fn pipeline_error_reports_stage_index_and_name() {
        let pipeline = pipeline_builder::<f64>()
            .stage("double", DoubleTransformer)
            .stage("fail", FailingTransformer)
            .stage("add_one", AddTransformer { offset: 1.0 })
            .build();

        let err = pipeline.execute(5.0).unwrap_err();
        assert_eq!(err.stage_index, 1);
        assert_eq!(err.stage_name, "fail");
    }

    #[test]
    fn pipeline_with_adaptor_type_conversion() {
        let pipeline = pipeline_builder::<i32>()
            .stage("int_to_f64", Adaptor::new("int_to_f64", |x: i32| Ok(x as f64)))
            .stage("double", DoubleTransformer)
            .stage("f64_to_string", Adaptor::new("f64_to_string", |x: f64| Ok(format!("{:.1}", x))))
            .build();

        assert_eq!(pipeline.execute(5).unwrap(), "10.0");
    }

    #[test]
    fn pipeline_composition_equivalence() {
        let pipeline = pipeline_builder::<f64>()
            .stage("double", DoubleTransformer)
            .stage("add_three", AddTransformer { offset: 3.0 })
            .stage("double_again", DoubleTransformer)
            .build();

        let input = 7.0;
        let pipeline_result = pipeline.execute(input).unwrap();

        // Manual application: double(7) = 14, add_three(14) = 17, double(17) = 34
        let manual_result = DoubleTransformer
            .transform(input)
            .and_then(|x| AddTransformer { offset: 3.0 }.transform(x))
            .and_then(|x| DoubleTransformer.transform(x))
            .unwrap();

        assert_eq!(pipeline_result, manual_result);
    }

    #[test]
    fn empty_pipeline_passes_through() {
        let pipeline: Pipeline<f64, f64> = pipeline_builder::<f64>().build();

        assert_eq!(pipeline.execute(42.0).unwrap(), 42.0);
        assert_eq!(pipeline.stage_count(), 0);
    }

    #[test]
    fn pipeline_error_at_first_stage() {
        let pipeline = pipeline_builder::<f64>()
            .stage("fail", FailingTransformer)
            .stage("double", DoubleTransformer)
            .build();

        let err = pipeline.execute(5.0).unwrap_err();
        assert_eq!(err.stage_index, 0);
        assert_eq!(err.stage_name, "fail");
    }

    #[test]
    fn pipeline_error_display() {
        let pipeline = pipeline_builder::<f64>()
            .stage("my_stage", FailingTransformer)
            .build();

        let err = pipeline.execute(1.0).unwrap_err();
        let display = format!("{}", err);
        assert!(display.contains("stage 0"));
        assert!(display.contains("my_stage"));
    }
}
