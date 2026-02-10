//! GBA Prompt Manager - Template-based prompt management
//!
//! This crate provides prompt management functionality using minijinja
//! for template rendering, YAML file loading, cache, and validation.

pub mod cache;
pub mod error;
pub mod loader;
pub mod manager;
pub mod validation;

pub use cache::{CacheStats, MemoryCache};
pub use error::{Error, Result};
pub use loader::{load_from_path, load_from_str, LoadedTemplate};
pub use manager::PromptManager;
pub use validation::{extract_variables, validate_context, validate_template_source};
