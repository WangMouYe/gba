//! TaskOrchestrator: execute multiple tasks with optional retry

use crate::engine::Engine;
use crate::error::Result;
use crate::types::{Task, TaskResult};
use std::time::Duration;
use tracing::{debug, info};

/// Runs multiple tasks in sequence with optional retry
#[derive(Debug)]
pub struct TaskOrchestrator {
    max_retries: u32,
}

impl Default for TaskOrchestrator {
    fn default() -> Self {
        Self { max_retries: 3 }
    }
}

impl TaskOrchestrator {
    /// Create with default retry count (3)
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set max retries per task
    #[must_use]
    pub fn with_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    /// Run tasks in order. Returns results in order; first error aborts unless retries exhausted.
    ///
    /// # Errors
    ///
    /// Returns an error if any task fails after all retries
    pub async fn run_sequence(
        &self,
        engine: &mut Engine,
        tasks: &[Task],
    ) -> Result<Vec<TaskResult>> {
        let mut results = Vec::with_capacity(tasks.len());
        for (i, task) in tasks.iter().enumerate() {
            info!("Orchestrator running task {}/{}", i + 1, tasks.len());
            let mut last_err = None;
            for attempt in 0..=self.max_retries {
                if attempt > 0 {
                    debug!("Retry {} for task {}", attempt, i + 1);
                    tokio::time::sleep(Duration::from_millis(100 * u64::from(attempt))).await;
                }
                match engine.execute(task).await {
                    Ok(r) => {
                        results.push(r);
                        last_err = None;
                        break;
                    }
                    Err(e) => {
                        last_err = Some(e);
                    }
                }
            }
            if let Some(e) = last_err {
                return Err(e);
            }
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Task;

    #[tokio::test]
    async fn orchestrator_run_empty() {
        let orch = TaskOrchestrator::new();
        let mut engine = Engine::new().unwrap();
        let results = orch.run_sequence(&mut engine, &[]).await.unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn orchestrator_run_one() {
        let orch = TaskOrchestrator::new();
        let mut engine = Engine::new().unwrap();
        let tasks = [Task::new("echo test".to_string())];
        // May fail without API key; we only check it doesn't panic
        let _ = orch.run_sequence(&mut engine, &tasks).await;
    }
}
