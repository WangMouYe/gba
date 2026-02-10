//! Core types for task execution and context

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Execution configuration for the agent
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    /// Claude API key (or set CLAUDE_API_KEY / ANTHROPIC_API_KEY in env)
    pub api_key: Option<String>,
    /// Model name (e.g. claude-sonnet-4-5)
    pub model: Option<String>,
    /// Maximum tokens for response
    pub max_tokens: Option<usize>,
    /// Sampling temperature
    pub temperature: Option<f32>,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            model: Some("claude-sonnet-4-5".to_string()),
            max_tokens: Some(4096),
            temperature: None,
        }
    }
}

/// Task to execute (prompt + optional context)
#[derive(Debug, Clone)]
pub struct Task {
    /// Rendered prompt text sent to the agent
    pub prompt: String,
    /// Optional context for session / recovery
    pub context: Option<Context>,
    /// Optional metadata (e.g. task_id, feature_name)
    pub metadata: HashMap<String, String>,
}

/// Result of a single task execution
#[derive(Debug, Clone)]
pub struct TaskResult {
    /// Combined text output from the agent
    pub output: String,
    /// Updated context after execution
    pub context: Context,
    /// Metadata (e.g. model used, token count if available)
    pub metadata: HashMap<String, String>,
}

/// Execution context (session state, resume info)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Context {
    /// Session identifier
    pub session_id: Option<String>,
    /// Optional resume / checkpoint data
    pub resume_data: Option<String>,
    /// Extra key-value context
    #[serde(default)]
    pub extra: HashMap<String, String>,
}

impl Task {
    /// Create a task with only a prompt
    #[must_use]
    pub fn new(prompt: String) -> Self {
        Self {
            prompt,
            context: None,
            metadata: HashMap::new(),
        }
    }

    /// Builder-style: set context
    #[must_use]
    pub fn with_context(mut self, context: Context) -> Self {
        self.context = Some(context);
        self
    }

    /// Builder-style: set metadata
    #[must_use]
    pub fn with_metadata(mut self, key: &str, value: String) -> Self {
        self.metadata.insert(key.to_string(), value);
        self
    }
}
