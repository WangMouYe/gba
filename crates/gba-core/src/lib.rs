//! GBA Core - Core execution engine for Claude Agent SDK
//!
//! This crate provides the core execution engine that wraps the Claude Agent SDK,
//! allowing users to easily add new functionality around a repository.

pub mod context;
pub mod engine;
pub mod error;
pub mod executor;
pub mod orchestrator;
pub mod types;

pub use context::ContextManager;
pub use engine::Engine;
pub use error::{Error, Result};
pub use executor::AgentExecutor;
pub use orchestrator::TaskOrchestrator;
pub use types::{Context, ExecutorConfig, Task, TaskResult};
