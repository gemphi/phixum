/// Versioned model artifact descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelArtifact {
    /// Model name.
    pub name: String,
    /// Model version.
    pub version: String,
    /// Artifact URI.
    pub uri: String,
}

/// In-memory model registry facade.
#[derive(Debug, Default, Clone)]
pub struct ModelRegistry {
    active: Option<ModelArtifact>,
}

impl ModelRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Promotes a model artifact.
    pub fn promote(&mut self, artifact: ModelArtifact) {
        self.active = Some(artifact);
    }

    /// Returns the active artifact.
    pub fn active(&self) -> Option<&ModelArtifact> {
        self.active.as_ref()
    }
}
