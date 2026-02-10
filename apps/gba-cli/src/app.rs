//! Application state and context

use anyhow::Result;
use gba_core::Engine;
use gba_pm::PromptManager;
use std::path::Path;
use tracing::debug;

use crate::config::AppConfig;

/// Main application context
#[derive(Debug)]
pub struct App {
    engine: Engine,
    prompt_manager: PromptManager,
    config: AppConfig,
}

impl App {
    /// Create a new application instance, loading config from the current directory if present.
    ///
    /// # Errors
    ///
    /// Returns an error if the application cannot be initialized
    pub fn new() -> Result<Self> {
        Self::new_with_config_dir(std::env::current_dir().as_deref().unwrap_or(Path::new(".")))
    }

    /// Create a new application instance, loading config from the given directory.
    ///
    /// # Errors
    ///
    /// Returns an error if the application cannot be initialized
    pub fn new_with_config_dir(dir: &Path) -> Result<Self> {
        debug!("Initializing GBA application");
        let engine = Engine::new()?;
        let prompt_manager = PromptManager::new()?;
        let config = AppConfig::load_from_dir(dir).unwrap_or_default();
        config.validate()?;

        Ok(Self {
            engine,
            prompt_manager,
            config,
        })
    }

    /// Get a reference to the engine
    #[must_use]
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Get a mutable reference to the engine (for execute)
    #[must_use]
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// Get a reference to the prompt manager
    #[must_use]
    pub fn prompt_manager(&self) -> &PromptManager {
        &self.prompt_manager
    }

    /// Get a reference to the loaded application config
    #[must_use]
    pub fn config(&self) -> &AppConfig {
        &self.config
    }
}
