use std::collections::HashSet;

/// Bearer-token authenticator for gRPC metadata.
#[derive(Debug, Clone)]
pub struct TokenAuthenticator {
    allowed_tokens: HashSet<String>,
}

impl TokenAuthenticator {
    /// Creates an authenticator from allowed tokens.
    pub fn new(tokens: impl IntoIterator<Item = String>) -> Self {
        Self {
            allowed_tokens: tokens.into_iter().collect(),
        }
    }

    /// Returns true if the token is allowed.
    pub fn validate(&self, token: &str) -> bool {
        self.allowed_tokens.contains(token)
    }
}
