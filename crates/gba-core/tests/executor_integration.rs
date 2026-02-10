//! Integration tests for executor (no live API key required for basic tests)

use gba_core::{AgentExecutor, ContextManager, ExecutorConfig, Task};

#[test]
fn executor_creation() {
    let config = ExecutorConfig::default();
    let cm = ContextManager::new();
    let _executor = AgentExecutor::new(config, cm);
}

#[test]
fn task_builder() {
    let task = Task::new("hello".to_string())
        .with_metadata("id", "t1".to_string());
    assert_eq!(task.prompt, "hello");
    assert_eq!(task.metadata.get("id"), Some(&"t1".to_string()));
}

#[tokio::test]
async fn executor_execute_returns_result() {
    let config = ExecutorConfig::default();
    let cm = ContextManager::new();
    let mut executor = AgentExecutor::new(config, cm);
    let task = Task::new("Say exactly: OK".to_string());
    // Without valid API key this may fail; we only check it compiles and returns Result
    let result = executor.execute(&task).await;
    let _ = result; // may be Err(ClaudeAgent(...))
}
