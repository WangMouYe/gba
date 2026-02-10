//! Executor module: agent execution and config

mod agent;
mod config;

pub use agent::AgentExecutor;
pub use config::{to_sdk_options, ExecutorConfigRef};
