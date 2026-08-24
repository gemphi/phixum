use serde::{Deserialize, Serialize};

/// Unique identifier for an engine component or actor.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ComponentId(pub String);

impl ComponentId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lifecycle state for actor/system components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComponentState {
    Uninitialized,
    Starting,
    Running,
    Stopping,
    Stopped,
    Faulted,
}

/// Trait defining lifecycle hooks for system components.
pub trait Lifecycle {
    fn start(&mut self) -> Result<(), String>;
    fn stop(&mut self) -> Result<(), String>;
    fn state(&self) -> ComponentState;
}

/// Base trait for engine components.
pub trait Component: Lifecycle {
    fn id(&self) -> &ComponentId;
}
