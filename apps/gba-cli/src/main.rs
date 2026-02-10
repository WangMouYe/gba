//! GBA CLI - Command-line interface for GBA

use anyhow::Result;
use clap::Parser;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

use gba_cli::{app::App, commands::Cli};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    // Verbose flag: enable debug logging
    let level = if cli.verbose { Level::DEBUG } else { Level::INFO };
    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    info!("Starting GBA CLI");

    let mut app = App::new()?;
    cli.run(&mut app).await?;

    Ok(())
}
