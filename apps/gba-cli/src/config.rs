//! Configuration loading (.gbarc, config.yml, environment)

use anyhow::Result;
use serde::Deserialize;
use std::path::Path;

/// Application configuration (subset of design config.yml)
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    /// Project section
    #[serde(default)]
    pub project: ProjectConfig,
    /// API section (optional)
    pub api: Option<ApiConfig>,
}

/// Project settings
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectConfig {
    /// Project name
    pub name: Option<String>,
    /// Project description
    pub description: Option<String>,
    /// Default branch (e.g. main)
    pub default_branch: Option<String>,
    /// Template directory (relative to config dir or cwd)
    pub template_dir: Option<String>,
}

/// API settings
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiConfig {
    /// Model name
    pub model: Option<String>,
    /// API key (often from env)
    pub api_key: Option<String>,
}

impl AppConfig {
    /// Load config from the current directory: tries `.gbarc`, `config.yml`, `config.yaml`.
    /// Then overlays environment variables (GBA_PROJECT_NAME, GBA_DEFAULT_BRANCH, CLAUDE_API_KEY, etc.).
    /// Missing file is not an error; returns default config.
    pub fn load_from_dir(dir: &Path) -> Result<Self> {
        let mut config = Self::default();
        let candidates = ["config.yml", "config.yaml", ".gbarc"];
        for name in candidates {
            let path = dir.join(name);
            if path.is_file() {
                config = Self::load_from_path(&path)?;
                break;
            }
        }
        config.apply_env_overrides();
        Ok(config)
    }

    /// Override with environment variables (priority: env > file > default)
    fn apply_env_overrides(&mut self) {
        if let Ok(v) = std::env::var("GBA_PROJECT_NAME") {
            self.project.name = Some(v);
        }
        if let Ok(v) = std::env::var("GBA_DEFAULT_BRANCH") {
            self.project.default_branch = Some(v);
        }
        if let Ok(v) = std::env::var("CLAUDE_API_KEY").or_else(|_| std::env::var("ANTHROPIC_API_KEY")) {
            self.api.get_or_insert_with(Default::default).api_key = Some(v);
        }
    }

    /// Validate config (e.g. project name non-empty if set)
    pub fn validate(&self) -> Result<()> {
        if let Some(ref name) = self.project.name {
            if name.trim().is_empty() {
                anyhow::bail!("project.name must be non-empty when set");
            }
        }
        Ok(())
    }

    /// Load config from a single file (YAML or compatible)
    pub fn load_from_path(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_yaml::from_str(&content).unwrap_or_default();
        Ok(config)
    }

    /// Project name or a fallback
    #[must_use]
    pub fn project_name(&self) -> String {
        self.project
            .name
            .clone()
            .unwrap_or_else(|| "my-project".to_string())
    }

    /// Default branch or "main"
    #[must_use]
    pub fn default_branch(&self) -> String {
        self.project
            .default_branch
            .clone()
            .unwrap_or_else(|| "main".to_string())
    }

    /// Template directory (default "templates")
    #[must_use]
    pub fn template_dir(&self) -> std::path::PathBuf {
        self.project
            .template_dir
            .as_deref()
            .unwrap_or("templates")
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let c = AppConfig::default();
        assert_eq!(c.project_name(), "my-project");
        assert_eq!(c.default_branch(), "main");
    }

    #[test]
    fn validate_accepts_default() {
        let c = AppConfig::default();
        assert!(c.validate().is_ok());
    }

    #[test]
    fn validate_rejects_empty_name() {
        let mut c = AppConfig::default();
        c.project.name = Some("  ".to_string());
        assert!(c.validate().is_err());
    }

    #[test]
    fn template_dir_default() {
        let c = AppConfig::default();
        assert_eq!(c.template_dir().to_str(), Some("templates"));
    }
}
