//! Prelude module re-exporting primary engine types.
//!
//! Import with `use phi_ml::prelude::*;` to get all primary types.

pub use crate::phifly::aoc::AOCSignal;
pub use crate::phifly::flow_field::FlowField;
pub use crate::phifly::gemgum::Gemgum;
pub use crate::phifly::phiton::calculate_resonance;
pub use crate::phifly::PhiFlyEngine;
pub use crate::veenux::VenusEngine;

/// Re-export of `phical::qnt::PhiTon` as the primary Phiton type.
pub use phical::qnt::PhiTon as Phiton;

#[cfg(feature = "gpu")]
pub use crate::compute::ComputeBackend;
