//! Template file loader (YAML, JSON, TOML)

use crate::error::{Error, Result};
use serde::Deserialize;
use std::path::Path;

/// In-memory representation of a loaded template file (YAML)
#[derive(Debug, Clone)]
pub struct LoadedTemplate {
    /// Template name (from file or `name` field)
    pub name: String,
    /// Raw template source (Jinja/minijinja)
    pub source: String,
    /// Optional description
    pub description: Option<String>,
    /// Optional version
    pub version: Option<String>,
}

/// YAML structure of a template file (e.g. init.yml)
#[derive(Debug, Deserialize)]
struct TemplateFileYaml {
    /// Template name
    name: Option<String>,
    /// Human-readable description
    description: Option<String>,
    /// Version string
    version: Option<String>,
    /// Main template content (Jinja)
    #[serde(default)]
    template: String,
    /// Alternative field name for template content
    #[serde(default)]
    prompt: String,
}

/// Load a template from a file (YAML, JSON, or TOML by extension)
///
/// # Errors
///
/// Returns an error if the file cannot be read or parsed.
pub fn load_from_path(path: &Path) -> Result<LoadedTemplate> {
    let content = std::fs::read_to_string(path).map_err(Error::Io)?;
    let mut t = match path.extension().and_then(|e| e.to_str()) {
        Some("json") => load_from_json_str(&content)?,
        Some("toml") => load_from_toml_str(&content)?,
        _ => load_from_str(&content)?,
    };
    if t.name == "template" {
        t.name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("template")
            .to_string();
    }
    Ok(t)
}

/// Load from JSON string (same structure: name, template or prompt)
pub fn load_from_json_str(content: &str) -> Result<LoadedTemplate> {
    let yaml: TemplateFileYaml = serde_json::from_str(content)
        .map_err(|e| Error::Other(format!("Invalid template JSON: {}", e)))?;
    template_from_parsed(yaml)
}

/// Load from TOML string
pub fn load_from_toml_str(content: &str) -> Result<LoadedTemplate> {
    let yaml: TemplateFileYaml = toml::from_str(content)
        .map_err(|e| Error::Other(format!("Invalid template TOML: {}", e)))?;
    template_from_parsed(yaml)
}

/// Load a template from a YAML string
///
/// The string must be valid YAML with a `template:` or `prompt:` field containing
/// the Jinja/minijinja source.
pub fn load_from_str(content: &str) -> Result<LoadedTemplate> {
    let yaml: TemplateFileYaml = serde_yaml::from_str(content)
        .map_err(|e| Error::Other(format!("Invalid template YAML: {}", e)))?;
    template_from_parsed(yaml)
}

fn template_from_parsed(yaml: TemplateFileYaml) -> Result<LoadedTemplate> {
    let source = if !yaml.template.is_empty() {
        yaml.template
    } else if !yaml.prompt.is_empty() {
        yaml.prompt
    } else {
        return Err(Error::Other(
            "Template must contain 'template' or 'prompt' with content".to_string(),
        ));
    };
    let name = yaml
        .name
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "template".to_string());
    Ok(LoadedTemplate {
        name,
        source,
        description: yaml.description,
        version: yaml.version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_from_str_requires_template_or_prompt() {
        let yaml = "name: foo\n";
        let r = load_from_str(yaml);
        assert!(r.is_err());
    }

    #[test]
    fn load_from_str_parses_template_field() {
        let yaml = r#"
name: init
description: Init task
template: |
  Hello {{ name }}
"#;
        let t = load_from_str(yaml).unwrap();
        assert_eq!(t.name, "init");
        assert_eq!(t.description.as_deref(), Some("Init task"));
        assert!(t.source.contains("Hello {{ name }}"));
    }

    #[test]
    fn load_from_str_parses_prompt_field() {
        let yaml = r#"
name: spec
prompt: |
  Spec {{ feature }}
"#;
        let t = load_from_str(yaml).unwrap();
        assert_eq!(t.name, "spec");
        assert!(t.source.contains("Spec {{ feature }}"));
    }

    #[test]
    fn load_from_str_default_name() {
        let yaml = r#"
template: |
  content
"#;
        let t = load_from_str(yaml).unwrap();
        assert_eq!(t.name, "template");
    }

    #[test]
    fn load_from_json_str() {
        let json = r#"{"name":"j1","template":"Hi {{ x }}"}"#;
        let t = load_from_json_str(json).unwrap();
        assert_eq!(t.name, "j1");
        assert!(t.source.contains("Hi {{ x }}"));
    }

    #[test]
    fn load_from_toml_str() {
        let toml = r#"name = "t1"
template = "Bye {{ y }}"
"#;
        let t = load_from_toml_str(toml).unwrap();
        assert_eq!(t.name, "t1");
        assert!(t.source.contains("Bye {{ y }}"));
    }
}
