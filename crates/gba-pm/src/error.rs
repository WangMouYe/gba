//! Error types for gba-pm

use thiserror::Error;

/// Result type alias for gba-pm operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for gba-pm
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum Error {
    /// Minijinja template error
    #[error("Template error: {0}")]
    Template(#[from] minijinja::Error),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Generic error with context
    #[error("{0}")]
    Other(String),
}
