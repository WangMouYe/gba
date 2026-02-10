//! Prompt manager implementation

use crate::cache::MemoryCache;
use crate::error::Result;
use crate::validation::validate_template_source;
use minijinja::Environment;
use std::path::Path;
use tracing::{debug, info};

/// Prompt manager for handling template-based prompts (with optional cache)
#[derive(Debug)]
pub struct PromptManager {
    env: Environment<'static>,
    cache: Option<MemoryCache>,
}

impl PromptManager {
    /// Create a new prompt manager (no cache)
    ///
    /// # Errors
    ///
    /// Returns an error if the manager cannot be initialized
    pub fn new() -> Result<Self> {
        Self::with_cache(None)
    }

    /// Create with optional cache (Some(MemoryCache::new()) to enable)
    ///
    /// # Errors
    ///
    /// Returns an error if the manager cannot be initialized
    pub fn with_cache(cache: Option<MemoryCache>) -> Result<Self> {
        info!("Initializing GBA prompt manager");
        let env = Environment::new();
        Ok(Self { env, cache })
    }

    /// Cache statistics if cache is enabled
    #[must_use]
    pub fn cache_stats(&self) -> Option<crate::cache::CacheStats> {
        self.cache.as_ref().map(|c| c.stats())
    }

    /// Load a template from a YAML file and add it to the environment.
    /// Returns the template name for later use in `render`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or parsed.
    pub fn load_template_from_path(&mut self, path: &Path) -> Result<String> {
        let loaded = crate::loader::load_from_path(path)?;
        let name = loaded.name.clone();
        self.add_template(&loaded.name, &loaded.source)?;
        Ok(name)
    }

    /// Load a template from a YAML string and add it. Returns the template name.
    ///
    /// # Errors
    ///
    /// Returns an error if the string is not valid YAML or has no template content.
    pub fn load_template_from_str(&mut self, content: &str) -> Result<String> {
        let loaded = crate::loader::load_from_str(content)?;
        let name = loaded.name.clone();
        self.add_template(&loaded.name, &loaded.source)?;
        Ok(name)
    }

    /// Render a template with the given context.
    /// If validation is desired, call `validate_context` before render.
    ///
    /// # Errors
    ///
    /// Returns an error if template rendering fails
    pub fn render(&self, template_name: &str, context: &serde_json::Value) -> Result<String> {
        debug!("Rendering template: {}", template_name);
        let template = self.env.get_template(template_name)?;
        let rendered = template.render(context)?;
        Ok(rendered)
    }

    /// Validate template source (non-empty, basic checks)
    ///
    /// # Errors
    ///
    /// Returns an error if the source is invalid
    pub fn validate_source(&self, source: &str) -> Result<()> {
        validate_template_source(source)
    }

    /// Add a template to the environment
    ///
    /// # Errors
    ///
    /// Returns an error if the template cannot be added
    pub fn add_template(&mut self, name: &str, source: &str) -> Result<()> {
        debug!("Adding template: {}", name);
        let name: &'static str = Box::leak(name.to_owned().into_boxed_str());
        let source: &'static str = Box::leak(source.to_owned().into_boxed_str());
        self.env.add_template(name, source)?;
        Ok(())
    }
}

impl Default for PromptManager {
    fn default() -> Self {
        Self::new().expect("Failed to create default prompt manager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_succeeds() {
        let result = PromptManager::new();
        assert!(result.is_ok());
    }

    #[test]
    fn add_and_render() {
        let mut pm = PromptManager::new().unwrap();
        pm.add_template("t", "Hello {{ who }}!").unwrap();
        let ctx = serde_json::json!({ "who": "world" });
        let out = pm.render("t", &ctx).unwrap();
        assert_eq!(out, "Hello world!");
    }

    #[test]
    fn load_from_str_and_render() {
        let yaml = r#"
name: greet
template: |
  Hi {{ name }}
"#;
        let mut pm = PromptManager::new().unwrap();
        let name = pm.load_template_from_str(yaml).unwrap();
        assert_eq!(name, "greet");
        let ctx = serde_json::json!({ "name": "Alice" });
        let out = pm.render("greet", &ctx).unwrap();
        assert_eq!(out.trim(), "Hi Alice");
    }
}
