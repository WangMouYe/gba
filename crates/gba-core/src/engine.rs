//! Core execution engine (facade over AgentExecutor)

use crate::context::ContextManager;
use crate::error::Result;
use crate::executor::AgentExecutor;
use crate::types::{ExecutorConfig, Task};
use tracing::{debug, info};

/// Core execution engine for Claude Agent SDK (facade)
#[derive(Debug)]
pub struct Engine {
    executor: AgentExecutor,
}

impl Engine {
    /// Create a new engine instance with default config
    ///
    /// # Errors
    ///
    /// Returns an error if the engine cannot be initialized
    pub fn new() -> Result<Self> {
        Self::with_config(ExecutorConfig::default())
    }

    /// Create with explicit executor config
    ///
    /// # Errors
    ///
    /// Returns an error if the engine cannot be initialized
    pub fn with_config(config: ExecutorConfig) -> Result<Self> {
        info!("Initializing GBA core engine");
        let context_manager = ContextManager::new();
        let executor = AgentExecutor::new(config, context_manager);
        Ok(Self { executor })
    }

    /// Execute a task (one-shot)
    ///
    /// # Errors
    ///
    /// Returns an error if execution fails
    pub async fn execute(&mut self, task: &Task) -> Result<crate::types::TaskResult> {
        debug!("Executing task");
        self.executor.execute(task).await
    }

    /// Execute a task with streaming output
    pub async fn execute_stream(
        &mut self,
        task: &Task,
    ) -> Result<impl futures::Stream<Item = Result<String>>> {
        self.executor.execute_stream(task).await
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new().expect("Failed to create default engine")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Task;

    #[test]
    fn engine_new_succeeds() {
        let result = Engine::new();
        assert!(result.is_ok());
    }

    #[test]
    fn engine_default_succeeds() {
        let engine = Engine::default();
        assert!(std::mem::size_of_val(&engine) > 0);
    }

    #[tokio::test]
    async fn engine_execute_requires_task() {
        let mut engine = Engine::new().unwrap();
        let task = Task::new("Hello, echo OK".to_string());
        // May fail without API key; we only check it compiles and returns Result
        let result = engine.execute(&task).await;
        // If SDK returns error (e.g. no API key), we still have a valid code path
        let _ = result;
    }
}
