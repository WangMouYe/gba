//! Agent executor using Claude Agent SDK

use crate::context::ContextManager;
use crate::error::{Error, Result};
use crate::executor::config::to_sdk_options;
use crate::types::{Context, Task, TaskResult};
use claude_agent_sdk_rs::query;
use claude_agent_sdk_rs::query_stream;
use claude_agent_sdk_rs::ContentBlock;
use claude_agent_sdk_rs::Message;
use futures::StreamExt;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{debug, info};

use crate::types::ExecutorConfig;

/// Agent executor: runs tasks via Claude Agent SDK and manages context
#[derive(Debug)]
pub struct AgentExecutor {
    config: Arc<ExecutorConfig>,
    context_manager: ContextManager,
}

impl AgentExecutor {
    /// Create a new executor with the given config and context manager
    pub fn new(config: ExecutorConfig, context_manager: ContextManager) -> Self {
        info!("Creating AgentExecutor");
        Self {
            config: Arc::new(config),
            context_manager,
        }
    }

    /// Execute a task (one-shot, collect full output)
    ///
    /// # Errors
    ///
    /// Returns an error if the SDK call fails
    pub async fn execute(&mut self, task: &Task) -> Result<TaskResult> {
        debug!("Executing task (one-shot)");
        let options = to_sdk_options(&self.config);
        let messages = query(&task.prompt, Some(options))
            .await
            .map_err(Error::ClaudeAgent)?;

        let output = extract_text_from_messages(&messages);
        let context = task.context.clone().unwrap_or_default();
        let updated = self
            .context_manager
            .update_context(&context, &output)
            .unwrap_or(context);

        let mut metadata = HashMap::new();
        metadata.insert("mode".to_string(), "oneshot".to_string());

        Ok(TaskResult {
            output,
            context: updated,
            metadata,
        })
    }

    /// Execute a task with streaming output
    ///
    /// # Errors
    ///
    /// Returns an error if the SDK call fails
    pub async fn execute_stream(
        &mut self,
        task: &Task,
    ) -> Result<impl futures::Stream<Item = Result<String>>> {
        debug!("Executing task (stream)");
        let options = to_sdk_options(&self.config);
        let stream = query_stream(&task.prompt, Some(options))
            .await
            .map_err(Error::ClaudeAgent)?;

        let stream = stream.map(|r| {
            r.map_err(Error::ClaudeAgent).and_then(|msg| {
                Ok(extract_text_from_messages(&[msg]))
            })
        });

        Ok(stream)
    }

    /// Current context (if any)
    #[must_use]
    pub fn context(&self) -> Option<&Context> {
        self.context_manager.current()
    }
}

fn extract_text_from_messages(messages: &[Message]) -> String {
    let mut out = String::new();
    for msg in messages {
        if let Message::Assistant(assistant) = msg {
            for block in &assistant.message.content {
                if let ContentBlock::Text(text) = block {
                    out.push_str(&text.text);
                    out.push('\n');
                }
            }
        }
    }
    out.trim_end_matches('\n').to_string()
}
