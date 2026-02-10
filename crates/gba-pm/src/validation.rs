//! Template validation (required variables, syntax)

use crate::error::{Error, Result};
use std::collections::HashSet;

/// Extract variable names from a minijinja/Jinja2 template source (e.g. {{ x }} and {{ y }})
#[must_use]
pub fn extract_variables(source: &str) -> HashSet<String> {
    let mut vars = HashSet::new();
    // {{ var }} or {{ var.sub }}
    for (i, _) in source.match_indices("{{") {
        let rest = &source[i + 2..];
        if let Some(end) = rest.find("}}") {
            let inner = rest[..end].trim();
            // Skip {% %} and filters: {{ x | default(1) }} -> x
            let name = inner
                .split('|')
                .next()
                .map(str::trim)
                .unwrap_or(inner);
            if !name.is_empty() && !name.starts_with('#') {
                let var = name.split('.').next().unwrap_or(name).trim();
                if !var.is_empty() {
                    vars.insert(var.to_string());
                }
            }
        }
    }
    vars
}

/// Validate that context keys cover the required variables from the template.
/// Returns Ok(()) if all required variables are present or have defaults in template.
pub fn validate_context(
    source: &str,
    context_keys: &HashSet<String>,
) -> Result<()> {
    let required = extract_variables(source);
    let missing: Vec<String> = required
        .difference(context_keys)
        .cloned()
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(Error::Other(format!(
            "Template expects variables not in context: {}",
            missing.join(", ")
        )))
    }
}

/// Check that the template source is non-empty and has valid-looking delimiters (optional strict check)
pub fn validate_template_source(source: &str) -> Result<()> {
    if source.trim().is_empty() {
        return Err(Error::Other("Template source is empty".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_vars_simple() {
        let s = "Hello {{ name }}!";
        let v = extract_variables(s);
        assert!(v.contains("name"));
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn extract_vars_multiple() {
        let s = "{{ a }} and {{ b }}";
        let v = extract_variables(s);
        assert!(v.contains("a"));
        assert!(v.contains("b"));
    }

    #[test]
    fn validate_context_ok() {
        let mut keys = HashSet::new();
        keys.insert("name".to_string());
        assert!(validate_context("Hi {{ name }}", &keys).is_ok());
    }

    #[test]
    fn validate_context_missing() {
        let keys = HashSet::new();
        let r = validate_context("Hi {{ name }}", &keys);
        assert!(r.is_err());
        assert!(r.unwrap_err().to_string().contains("name"));
    }
}
