//! Executor configuration and SDK options mapping

use crate::types::ExecutorConfig;
use claude_agent_sdk_rs::ClaudeAgentOptions;
use std::sync::Arc;

/// Build ClaudeAgentOptions from ExecutorConfig for SDK calls
#[must_use]
pub fn to_sdk_options(config: &ExecutorConfig) -> ClaudeAgentOptions {
    let builder = ClaudeAgentOptions::builder();
    let builder = if let Some(ref model) = config.model {
        builder.model(model.clone())
    } else {
        builder
    };
    let builder = if let Some(max_tokens) = config.max_tokens {
        builder.max_tokens(max_tokens)
    } else {
        builder
    };
    // temperature may not be on all SDK versions; omit if build fails
    builder.build()
}

/// Shared config wrapper for use in executor
#[derive(Clone, Debug)]
pub struct ExecutorConfigRef(pub Arc<ExecutorConfig>);

impl ExecutorConfigRef {
    /// Create from config
    #[must_use]
    pub fn new(config: ExecutorConfig) -> Self {
        Self(Arc::new(config))
    }
}
