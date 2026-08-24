//! CoreMlPrimitives — unified container bundling all phi-ml primitives.
//!
//! Provides a single struct that bundles phitons, phigum, gemgum, and venus
//! for easy initialization and passing around the complete engine state.

use std::collections::HashMap;

use crate::phifly::Gemgum;
use crate::veenux::VenusEngine;

/// Phigum multi-scale spatial receptacle.
///
/// Defines a layered spatial structure with a configurable scale factor
/// for multi-resolution processing.
#[derive(Debug, Clone)]
pub struct Phigum {
    /// Layer weights for multi-scale spatial processing.
    pub layers: Vec<f32>,
    /// Scale factor applied across layers.
    pub scale_factor: f32,
}

/// Unified container bundling all phi-ml primitives.
///
/// Provides convenient initialization and builder methods for constructing
/// the complete phi-ml engine state as a single unit.
#[derive(Debug)]
pub struct CoreMlPrimitives {
    /// Phiton instances keyed by unique identifier.
    pub phitons: HashMap<u64, phical::qnt::PhiTon>,
    /// Multi-scale spatial receptacle.
    pub phigum: Phigum,
    /// Temporal decay fusion layer.
    pub gemgum: Gemgum,
    /// Symbolic spatial planner engine.
    pub venus: VenusEngine,
}

impl CoreMlPrimitives {
    /// Initialize all fields to default empty states.
    ///
    /// - `phitons`: empty HashMap
    /// - `phigum`: empty layers, scale_factor = 1.0
    /// - `gemgum`: temporal_decay = 0.95, capacity = 64
    /// - `venus`: default VenusEngine
    pub fn new() -> Self {
        Self {
            phitons: HashMap::new(),
            phigum: Phigum {
                layers: Vec::new(),
                scale_factor: 1.0,
            },
            gemgum: Gemgum::new(0.95, 64),
            venus: VenusEngine::new(),
        }
    }

    /// Builder method to set the venus engine.
    pub fn with_venus(mut self, venus: VenusEngine) -> Self {
        self.venus = venus;
        self
    }
}

impl Default for CoreMlPrimitives {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_creates_empty_phitons() {
        let primitives = CoreMlPrimitives::new();
        assert!(primitives.phitons.is_empty());
    }

    #[test]
    fn test_new_sets_gemgum_temporal_decay() {
        let primitives = CoreMlPrimitives::new();
        assert!((primitives.gemgum.temporal_decay - 0.95).abs() < 1e-6);
    }

    #[test]
    fn test_new_sets_phigum_defaults() {
        let primitives = CoreMlPrimitives::new();
        assert!(primitives.phigum.layers.is_empty());
        assert!((primitives.phigum.scale_factor - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_with_venus_sets_venus_field() {
        let mut custom_venus = VenusEngine::new();
        custom_venus.add_entity(Box::new(crate::veenux::VeeNuxStaticObstacle::new(
            "test_wall",
            glam::Vec3::new(1.0, 0.0, 0.0),
            glam::Vec3::splat(0.5),
        )));

        let primitives = CoreMlPrimitives::new().with_venus(custom_venus);
        assert_eq!(primitives.venus.get_entities().len(), 1);
    }
}
