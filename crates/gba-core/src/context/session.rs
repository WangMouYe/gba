//! Session state for execution context

use crate::types::Context;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// In-memory session state
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Session {
    /// Current context
    pub context: Option<Context>,
    /// Last output (for resume)
    pub last_output: Option<String>,
    /// Session metadata
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

impl Session {
    /// Create a new empty session
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set current context
    pub fn set_context(&mut self, ctx: Context) {
        self.context = Some(ctx);
    }

    /// Take current context
    pub fn take_context(&mut self) -> Option<Context> {
        self.context.take()
    }

    /// Get current context by reference
    #[must_use]
    pub fn context(&self) -> Option<&Context> {
        self.context.as_ref()
    }
}
