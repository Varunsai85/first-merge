//! The error type shared by the whole crate.

use thiserror::Error;

/// Everything that can go wrong in this crate.
#[derive(Debug, Error)]
pub enum Error {
    /// No git repository could be opened at the given path. Holds the reason.
    #[error("could not open the git repository: {0}")]
    Open(String),

    /// The repository opened, but reading something inside it failed. Holds the reason.
    #[error("could not read the repository: {0}")]
    Read(String),
}

/// Shortcut for a `Result` that uses this crate's [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
