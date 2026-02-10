//! Error types for gba-core

use thiserror::Error;

/// Result type alias for gba-core operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for gba-core
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum Error {
    /// Claude Agent SDK error
    #[error("Claude Agent SDK error: {0}")]
    ClaudeAgent(#[from] claude_agent_sdk_rs::ClaudeError),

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_other_display() {
        let e = Error::Other("test message".to_string());
        assert!(e.to_string().contains("test message"));
    }

    #[test]
    fn error_io_from() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let e: Error = io_err.into();
        assert!(e.to_string().contains("file not found"));
    }
}
