//! phixum-persistence - PostgreSQL persistence via sqlx, HotStuff three-phase commit,
//! WAL fallback, and migration runner.

pub mod commit;
pub mod repository;
pub mod wal;

pub use commit::{CommitPhase, PendingFill};
pub use repository::PersistenceRepository;
pub use wal::{WalBuffer, WalRecord};

#[cfg(test)]
mod tests;
