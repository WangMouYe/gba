//! Output formatting: color, JSON, progress

use colored::Colorize;
use serde::Serialize;

/// Output format for CLI results
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable with color
    #[default]
    Text,
    /// JSON for scripting
    Json,
}

/// Print success message (green when Text format)
pub fn success(msg: &str, format: OutputFormat) {
    match format {
        OutputFormat::Text => println!("{}", msg.green()),
        OutputFormat::Json => println!("{{\"ok\":true,\"message\":{}}}", serde_json::to_string(msg).unwrap_or_default()),
    }
}

/// Print error message (red when Text format)
pub fn error_msg(msg: &str, format: OutputFormat) {
    match format {
        OutputFormat::Text => eprintln!("{}", msg.red()),
        OutputFormat::Json => eprintln!("{{\"ok\":false,\"error\":{}}}", serde_json::to_string(msg).unwrap_or_default()),
    }
}

/// Print info line
pub fn info_line(msg: &str, format: OutputFormat) {
    match format {
        OutputFormat::Text => println!("{}", msg.bright_blue()),
        OutputFormat::Json => {}
    }
}

/// Emit a JSON object for scripting
pub fn json<T: Serialize>(value: &T) {
    if let Ok(s) = serde_json::to_string(value) {
        println!("{}", s);
    }
}
