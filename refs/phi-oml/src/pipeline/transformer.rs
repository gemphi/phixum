//! Composable stateless data transformation protocol.
//!
//! The `TransformerProtocol` trait defines a composable pipeline component that
//! transforms input data of one type into output data of another type. Implementations
//! are stateless — they carry configuration but do not learn from data.
//!
//! # Examples
//!
//! ```ignore
//! use phi_oml::pipeline::TransformerProtocol;
//! use phi_oml::error::PhiMlError;
//!
//! struct DoubleTransformer;
//!
//! impl TransformerProtocol for DoubleTransformer {
//!     type Input = f64;
//!     type Output = f64;
//!
//!     fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
//!         Ok(input * 2.0)
//!     }
//! }
//! ```

use crate::error::PhiMlError;

/// A composable pipeline component that transforms input data of one type
/// into output data of another type.
///
/// Transformers are stateless — they carry configuration parameters but do not
/// learn from data. For trainable components, see [`EstimatorProtocol`](super::EstimatorProtocol).
///
/// # Associated Types
///
/// - `Input` — the type of data consumed by this transformer
/// - `Output` — the type of data produced by this transformer
///
/// # Composition
///
/// Transformers can be chained sequentially in a [`Pipeline`](super::Pipeline),
/// where the `Output` type of one stage matches the `Input` type of the next.
pub trait TransformerProtocol {
    /// The type of data this transformer accepts.
    type Input;

    /// The type of data this transformer produces.
    type Output;

    /// Apply the transformation to the given input.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError` if the transformation fails (e.g., invalid input
    /// dimensions, missing model file, or computation error).
    fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError>;
}
