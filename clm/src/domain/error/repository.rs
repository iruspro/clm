//! [`RepoError`] — the one error every repository trait reports through.

use thiserror::Error;

/// An error from a repository operation.
///
/// Deliberately storage-agnostic: the domain declares the traits, so it cannot
/// name a `rusqlite` type. Adapters flatten theirs into
/// [`Storage`](Self::Storage) as text.
#[derive(Error, Debug)]
pub enum RepoError {
    /// The requested entity does not exist.
    #[error("not found")]
    NotFound,
    /// The underlying storage failed.
    #[error("storage error: {0}")]
    Storage(String),
}
