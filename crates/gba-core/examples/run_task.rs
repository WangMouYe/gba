//! Example: run a single task with gba-core
//!
//! Run with: cargo run -p gba-core --example run_task -- "Your task here"
//! Requires CLAUDE_API_KEY or ANTHROPIC_API_KEY in environment.

use gba_core::{Engine, Task};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let task_desc = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Say hello in one sentence.".to_string());
    let mut engine = Engine::new()?;
    let task = Task::new(task_desc);
    let result = engine.execute(&task).await?;
    println!("Output:\n{}", result.output);
    Ok(())
}
