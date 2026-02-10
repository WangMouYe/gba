//! CLI commands and argument parsing

use anyhow::{Context as AnyhowContext, Result};
use clap::{Parser, Subcommand, ValueEnum};
use futures::StreamExt;
use serde::Serialize;
use std::path::Path;
use tracing::info;

use crate::app::App;
use crate::output::{self, OutputFormat};

/// Output format choice
#[derive(Debug, Clone, Copy, ValueEnum, Default)]
pub enum OutputFormatArg {
    #[default]
    Text,
    Json,
}

impl From<OutputFormatArg> for OutputFormat {
    fn from(a: OutputFormatArg) -> Self {
        match a {
            OutputFormatArg::Text => OutputFormat::Text,
            OutputFormatArg::Json => OutputFormat::Json,
        }
    }
}

/// GBA CLI - Geektine Bootcamp Agent Command Line Interface
#[derive(Parser, Debug)]
#[command(name = "gba")]
#[command(about = "GBA CLI - A tool for managing Claude Agent SDK workflows")]
#[command(version)]
pub struct Cli {
    /// Output format
    #[arg(short, long, value_enum, default_value_t = OutputFormatArg::Text)]
    pub output: OutputFormatArg,

    /// Verbose / debug logging
    #[arg(short, long)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Run a task (alias: execute)
    Run {
        /// Task name or prompt text
        task: String,
        /// Stream output instead of buffering
        #[arg(short, long)]
        stream: bool,
    },
    /// Execute a task (same as run)
    Execute {
        /// Task name or path
        task: String,
        #[arg(short, long)]
        stream: bool,
    },
    /// List available prompt templates
    List {
        /// Template directory (default from config)
        #[arg(short, long)]
        template_dir: Option<std::path::PathBuf>,
    },
    /// Manage prompts
    Prompt {
        #[command(subcommand)]
        action: PromptAction,
    },
    /// Interactive mode: read commands from stdin
    Interactive,
    /// Generate shell completion script
    Completion {
        /// Shell: bash, zsh, fish, powershell, elvish
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

#[derive(Subcommand, Debug)]
pub enum PromptAction {
    /// List available prompts
    List,
    /// Render a prompt with context
    Render {
        /// Prompt template name
        template: String,
        /// Context JSON file path
        context: Option<String>,
    },
}

impl Cli {
    /// Run the CLI application
    pub async fn run(&self, app: &mut App) -> Result<()> {
        let format: OutputFormat = self.output.into();
        match &self.command {
            Some(Commands::Run { task, stream }) | Some(Commands::Execute { task, stream }) => {
                run_execute(app, task, *stream, format).await
            }
            Some(Commands::List { template_dir }) => run_list(app, template_dir.as_deref(), format).await,
            Some(Commands::Prompt { action }) => run_prompt(app, action, format).await,
            Some(Commands::Interactive) => run_interactive(app, format).await,
            Some(Commands::Completion { shell }) => {
                run_completion(*shell);
                Ok(())
            }
            None => {
                println!("Use --help to see available commands");
                Ok(())
            }
        }
    }
}

async fn run_execute(
    app: &mut App,
    task: &str,
    stream: bool,
    format: OutputFormat,
) -> Result<()> {
    info!("Executing task: {}", task);
    let gba_task = gba_core::Task::new(task.to_string());
    if stream {
        let mut s = app.engine_mut().execute_stream(&gba_task).await?;
        while let Some(chunk) = s.next().await {
            let text = chunk?;
            if format == OutputFormat::Text {
                print!("{}", text);
            }
        }
        if format == OutputFormat::Text {
            println!();
        }
    } else {
        let pb = (format == OutputFormat::Text).then(|| {
            let s = indicatif::ProgressBar::new_spinner();
            s.set_message("Running task...");
            s
        });
        let result = app
            .engine_mut()
            .execute(&gba_task)
            .await
            .context("Task execution failed. Check CLAUDE_API_KEY or ANTHROPIC_API_KEY.")?;
        if let Some(pb) = pb {
            pb.finish_with_message("Done");
        }
        match format {
            OutputFormat::Text => {
                output::info_line(&format!("Task completed. Output length: {} chars", result.output.len()), format);
                println!("{}", result.output);
            }
            OutputFormat::Json => {
                #[derive(Serialize)]
                struct Out {
                    output: String,
                    output_len: usize,
                }
                output::json(&Out {
                    output: result.output,
                    output_len: result.output.len(),
                });
            }
        }
    }
    Ok(())
}

async fn run_list(
    app: &App,
    template_dir_override: Option<&Path>,
    format: OutputFormat,
) -> Result<()> {
    let dir = template_dir_override
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            let config_dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").into());
            config_dir.join(app.config().template_dir())
        });
    let mut names: Vec<String> = Vec::new();
    if dir.is_dir() {
        for e in std::fs::read_dir(&dir).context("Reading template directory")? {
            let e = e?;
            let p = e.path();
            if p.extension().map_or(false, |e| e == "yml" || e == "yaml" || e == "json" || e == "toml") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    names.push(stem.to_string());
                }
            }
        }
    }
    names.sort();
    match format {
        OutputFormat::Text => {
            output::info_line("Available prompt templates:", format);
            for n in &names {
                println!("  {}", n);
            }
        }
        OutputFormat::Json => output::json(&serde_json::json!({ "templates": names })),
    }
    Ok(())
}

async fn run_prompt(
    app: &App,
    action: &PromptAction,
    format: OutputFormat,
) -> Result<()> {
    match action {
        PromptAction::List => {
            let dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").into());
            let dir = dir.join(app.config().template_dir());
            let mut names: Vec<String> = Vec::new();
            if dir.is_dir() {
                for e in std::fs::read_dir(&dir).context("Reading template directory")? {
                    let e = e?;
                    let p = e.path();
                    if p.extension().map_or(false, |e| e == "yml" || e == "yaml") {
                        if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                            names.push(stem.to_string());
                        }
                    }
                }
            }
            names.sort();
            for n in &names {
                println!("{}", n);
            }
        }
        PromptAction::Render { template, context } => {
            let ctx = context
                .as_ref()
                .map(|p| std::fs::read_to_string(p))
                .transpose()?
                .map(|s| serde_json::from_str(&s))
                .transpose()?
                .unwrap_or_default();
            let rendered = app.prompt_manager().render(template, &ctx)?;
            println!("{}", rendered);
        }
    }
    Ok(())
}

async fn run_interactive(app: &mut App, format: OutputFormat) -> Result<()> {
    use std::io::{self, BufRead};
    output::info_line("GBA interactive mode. Commands: run <task>, list, quit", format);
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.context("Stdin read")?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.eq_ignore_ascii_case("quit") || line.eq_ignore_ascii_case("exit") {
            break;
        }
        if line.eq_ignore_ascii_case("list") {
            let _ = run_list(app, None, format).await;
            continue;
        }
        if let Some(task) = line.strip_prefix("run ") {
            let task = task.trim();
            if let Err(e) = run_execute(app, task, false, format).await {
                output::error_msg(&e.to_string(), format);
            }
            continue;
        }
        output::info_line("Unknown command. Use: run <task>, list, quit", format);
    }
    Ok(())
}

fn run_completion(shell: clap_complete::Shell) {
    let mut cmd = Cli::command();
    clap_complete::generate(shell, &mut cmd, "gba", &mut std::io::stdout());
}
