//! Context manager: holds session and optional persistence

use crate::context::Session;
use crate::error::Result;
use crate::types::Context;
use std::path::Path;
use tracing::debug;

/// Manages execution context and optional persistence
#[derive(Debug)]
pub struct ContextManager {
    session: Session,
    persist_path: Option<std::path::PathBuf>,
}

impl ContextManager {
    /// Create a new context manager (no persistence)
    pub fn new() -> Self {
        debug!("Creating ContextManager");
        Self {
            session: Session::new(),
            persist_path: None,
        }
    }

    /// Create with persistence to a directory (e.g. .gba/features/foo)
    pub fn with_persistence(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        debug!("Creating ContextManager with persistence: {}", path.display());
        Self {
            session: Session::new(),
            persist_path: Some(path),
        }
    }

    /// Update context with new output (e.g. append to resume_data)
    pub fn update_context(&mut self, current: &Context, output: &str) -> Result<Context> {
        let mut ctx = current.clone();
        ctx.resume_data = Some(output.to_string());
        self.session.set_context(ctx.clone());
        if let Some(ref p) = self.persist_path {
            self.save_to_dir(p)?;
        }
        Ok(ctx)
    }

    /// Set current context
    pub fn set_context(&mut self, ctx: Context) -> Result<()> {
        self.session.set_context(ctx);
        if let Some(ref p) = self.persist_path {
            self.save_to_dir(p)?;
        }
        Ok(())
    }

    /// Get current context by reference
    #[must_use]
    pub fn current(&self) -> Option<&Context> {
        self.session.context()
    }

    /// Load session from persistence directory (if configured)
    pub fn load_from_dir(&mut self, path: &Path) -> Result<()> {
        let state_path = path.join("state.json");
        if state_path.is_file() {
            let data = std::fs::read_to_string(&state_path)?;
            let session: Session = serde_json::from_str(&data)?;
            self.session = session;
        }
        Ok(())
    }

    /// Save session to directory
    fn save_to_dir(&self, path: &Path) -> Result<()> {
        std::fs::create_dir_all(path)?;
        let state_path = path.join("state.json");
        let data = serde_json::to_string_pretty(&self.session)?;
        std::fs::write(state_path, data)?;
        Ok(())
    }
}

impl Default for ContextManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Context;

    #[test]
    fn new_has_no_current() {
        let cm = ContextManager::new();
        assert!(cm.current().is_none());
    }

    #[test]
    fn set_and_current() {
        let mut cm = ContextManager::new();
        let ctx = Context {
            session_id: Some("s1".to_string()),
            ..Default::default()
        };
        cm.set_context(ctx).unwrap();
        assert!(cm.current().is_some());
        assert_eq!(cm.current().unwrap().session_id.as_deref(), Some("s1"));
    }
}
