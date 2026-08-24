//! Type conversion adaptor for pipeline stages.
//!
//! The [`Adaptor`] struct converts between incompatible types in a pipeline
//! by applying a user-provided mapping function. It implements
//! [`TransformerProtocol`](super::TransformerProtocol), allowing it to be used
//! as a stage in a [`Pipeline`](super::Pipeline).
//!
//! # Examples
//!
//! ```ignore
//! use phi_oml::pipeline::{Adaptor, TransformerProtocol};
//!
//! let int_to_float = Adaptor::new("int_to_float", |x: i32| Ok(x as f64));
//! assert_eq!(int_to_float.transform(42).unwrap(), 42.0);
//! ```

use crate::error::PhiMlError;
use super::TransformerProtocol;

/// Converts between incompatible types in a pipeline by applying a
/// user-provided mapping function.
///
/// `Adaptor` implements [`TransformerProtocol`] so it can be inserted as a
/// stage in a [`Pipeline`](super::Pipeline) wherever a type conversion is
/// needed between two stages with mismatched input/output types.
///
/// # Type Parameters
///
/// - `I` — the input type consumed by this adaptor
/// - `O` — the output type produced by this adaptor
pub struct Adaptor<I, O> {
    map_fn: Box<dyn Fn(I) -> Result<O, PhiMlError>>,
    name: String,
}

impl<I, O> Adaptor<I, O> {
    /// Create a new adaptor with the given name and mapping function.
    ///
    /// # Arguments
    ///
    /// * `name` — a descriptive name for this adaptor (used in error reporting)
    /// * `map_fn` — a function that converts from type `I` to type `O`
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use phi_oml::pipeline::Adaptor;
    ///
    /// let stringify = Adaptor::new("f64_to_string", |x: f64| Ok(format!("{:.2}", x)));
    /// ```
    pub fn new(name: impl Into<String>, map_fn: impl Fn(I) -> Result<O, PhiMlError> + 'static) -> Self {
        Self {
            map_fn: Box::new(map_fn),
            name: name.into(),
        }
    }

    /// Returns the name of this adaptor.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl<I, O> TransformerProtocol for Adaptor<I, O> {
    type Input = I;
    type Output = O;

    fn transform(&self, input: Self::Input) -> Result<Self::Output, PhiMlError> {
        (self.map_fn)(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptor_converts_types() {
        let adaptor = Adaptor::new("int_to_f64", |x: i32| Ok(x as f64));
        assert_eq!(adaptor.transform(42).unwrap(), 42.0);
    }

    #[test]
    fn adaptor_propagates_errors() {
        let adaptor = Adaptor::new("fail_on_negative", |x: i32| {
            if x < 0 {
                Err(PhiMlError::Runtime {
                    operation: "adaptor".to_string(),
                    cause: "negative input".to_string(),
                })
            } else {
                Ok(x as f64)
            }
        });

        assert!(adaptor.transform(10).is_ok());
        assert!(adaptor.transform(-1).is_err());
    }

    #[test]
    fn adaptor_name_is_accessible() {
        let adaptor = Adaptor::new("my_adaptor", |x: i32| Ok(x));
        assert_eq!(adaptor.name(), "my_adaptor");
    }
}
