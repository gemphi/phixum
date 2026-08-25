//! phixum-grpc - tonic gRPC server, protobuf definitions, bearer token auth,
//! and server-streaming RPCs.

pub mod auth;
pub mod service;
pub mod types;

pub use auth::TokenAuthenticator;
pub use service::PHIXUMServiceState;
pub use types::{OptionChainRequest, PortfolioGreeksRequest};

#[cfg(test)]
mod tests;
