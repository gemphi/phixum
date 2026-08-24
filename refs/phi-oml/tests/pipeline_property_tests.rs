//! Property-based tests for Pipeline composition and error propagation.
//!
//! Feature: phi-ml-apple-task-apis
//! - Property 33: Pipeline Composition Equivalence
//! - Property 34: Pipeline Error Propagation
//!
//! **Validates: Requirements 20.6, 20.7**

#![cfg(feature = "tabular")]

use phi_oml::error::PhiMlError;
use phi_oml::pipeline::{pipeline_builder, TransformerProtocol};
use proptest::prelude::*;

// ─── Test Transformers ──────────────────────────────────────────────────────

/// A transformer that multiplies its input by a constant factor.
struct MultiplyTransformer {
    factor: f64,
}

impl TransformerProtocol for MultiplyTransformer {
    type Input = f64;
    type Output = f64;

    fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
        Ok(input * self.factor)
    }
}

/// A transformer that adds a constant offset.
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

/// A transformer that always fails with a descriptive error.
struct FailingTransformer {
    name: String,
}

impl TransformerProtocol for FailingTransformer {
    type Input = f64;
    type Output = f64;

    fn transform(&self, _input: Self::Input) -> Result<Self::Output, PhiMlError> {
        Err(PhiMlError::Runtime {
            operation: self.name.clone(),
            cause: "intentional failure".to_string(),
        })
    }
}

// ─── Generators ─────────────────────────────────────────────────────────────

/// Generate a bounded f64 input to avoid overflow in multiply/add chains.
fn arb_input() -> impl Strategy<Value = f64> {
    -1000.0f64..1000.0f64
}

/// Generate a multiply factor in a reasonable range.
fn arb_factor() -> impl Strategy<Value = f64> {
    -10.0f64..10.0f64
}

/// Generate an add offset in a reasonable range.
fn arb_offset() -> impl Strategy<Value = f64> {
    -100.0f64..100.0f64
}

/// Generate a pipeline stage description: (factor, offset) pairs for
/// alternating multiply/add stages. Returns 1-5 stages.
fn arb_stages() -> impl Strategy<Value = Vec<(f64, f64)>> {
    prop::collection::vec((arb_factor(), arb_offset()), 1..=5)
}

// ─── Property Tests ─────────────────────────────────────────────────────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// Property 33: Pipeline Composition Equivalence
    ///
    /// For any Pipeline with N transformer stages and any valid input X,
    /// executing the pipeline SHALL produce the same result as manually
    /// applying stage_1(stage_2(...stage_N(X))).
    ///
    /// **Validates: Requirements 20.7**
    #[test]
    fn prop_pipeline_composition_equivalence(
        input in arb_input(),
        stages in arb_stages(),
    ) {
        // Build a pipeline with alternating multiply and add stages (f64 -> f64)
        let pipeline = {
            let mut b = pipeline_builder::<f64>();
            for (i, (factor, offset)) in stages.iter().enumerate() {
                b = b.stage(
                    format!("multiply_{}", i),
                    MultiplyTransformer { factor: *factor },
                ).stage(
                    format!("add_{}", i),
                    AddTransformer { offset: *offset },
                );
            }
            b.build()
        };

        let pipeline_result = pipeline.execute(input);

        // Manual application: apply each stage sequentially
        let mut manual_value = input;
        for (factor, offset) in &stages {
            manual_value = manual_value * factor;
            manual_value = manual_value + offset;
        }

        match pipeline_result {
            Ok(p) => {
                // Allow small floating-point tolerance
                let diff = (p - manual_value).abs();
                let tolerance = 1e-10 * manual_value.abs().max(1.0);
                prop_assert!(
                    diff <= tolerance,
                    "Pipeline result {} differs from manual result {} by {} (tolerance {})",
                    p, manual_value, diff, tolerance
                );
            }
            Err(e) => {
                prop_assert!(false, "Pipeline unexpectedly failed: {}", e);
            }
        }
    }

    /// Property 34: Pipeline Error Propagation
    ///
    /// For any Pipeline where stage K returns an error, the Pipeline SHALL
    /// halt at stage K and return a PipelineError indicating stage index K
    /// and the correct stage name.
    ///
    /// **Validates: Requirements 20.6**
    #[test]
    fn prop_pipeline_error_propagation(
        input in arb_input(),
        num_good_before in 0usize..5,
        num_good_after in 0usize..5,
    ) {
        // Build a pipeline with:
        // - num_good_before successful stages
        // - 1 failing stage at position K
        // - num_good_after successful stages (should never execute)
        let fail_stage_name = "failing_stage";
        let fail_index = num_good_before; // The failing stage is at this index

        let pipeline = {
            let mut b = pipeline_builder::<f64>();

            // Add good stages before the failing one
            for i in 0..num_good_before {
                b = b.stage(
                    format!("good_before_{}", i),
                    AddTransformer { offset: 1.0 },
                );
            }

            // Add the failing stage
            b = b.stage(
                fail_stage_name,
                FailingTransformer { name: fail_stage_name.to_string() },
            );

            // Add good stages after the failing one
            for i in 0..num_good_after {
                b = b.stage(
                    format!("good_after_{}", i),
                    AddTransformer { offset: 1.0 },
                );
            }

            b.build()
        };

        let result = pipeline.execute(input);

        // The pipeline MUST return an error
        prop_assert!(
            result.is_err(),
            "Pipeline should have failed at stage {} but succeeded with {:?}",
            fail_index,
            result.ok()
        );

        let err = result.unwrap_err();

        // The error must report the correct stage index
        prop_assert_eq!(
            err.stage_index,
            fail_index,
            "Expected error at stage index {} but got stage index {}",
            fail_index,
            err.stage_index
        );

        // The error must report the correct stage name
        prop_assert_eq!(
            &err.stage_name,
            fail_stage_name,
            "Expected stage name '{}' but got '{}'",
            fail_stage_name,
            &err.stage_name
        );
    }
}
