//! Integration tests for GBA CLI

use gba_cli::app::App;
use std::path::Path;

#[test]
fn app_new_succeeds() {
    let result = App::new();
    assert!(result.is_ok());
}

#[test]
fn app_new_with_config_dir_succeeds() {
    let dir = Path::new(".");
    let result = App::new_with_config_dir(dir);
    assert!(result.is_ok());
}

#[test]
fn app_exposes_engine_and_prompt_manager() {
    let app = App::new().unwrap();
    let _ = app.engine();
    let _ = app.prompt_manager();
    let config = app.config();
    assert_eq!(config.project_name(), "my-project");
    assert_eq!(config.default_branch(), "main");
}

#[test]
fn app_loads_config_from_dir_when_present() {
    use std::io::Write;
    let temp = tempfile::tempdir().unwrap();
    let content = r#"
project:
  name: "test-project"
  defaultBranch: "develop"
"#;
    std::fs::File::create(temp.path().join("config.yml"))
        .unwrap()
        .write_all(content.as_bytes())
        .unwrap();
    let app = App::new_with_config_dir(temp.path()).unwrap();
    assert_eq!(app.config().project_name(), "test-project");
    assert_eq!(app.config().default_branch(), "develop");
}
