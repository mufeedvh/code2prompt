//! Tests for TOML configuration functionality
//!
//! This module tests the TOML configuration loading, parsing, and integration
//! with the new Unix-style behavior.

mod common;

use code2prompt_core::sort::FileSortMethod;
use code2prompt_core::template::OutputFormat;
use common::*;
use predicates::prelude::*;
use predicates::str::contains;
use std::fs;
use tempfile::TempDir;

/// Test TOML configuration parsing
#[test]
fn test_toml_config_parsing() {
    let toml_content = r#"
default_output = "clipboard"
path = "./src"
include_patterns = ["*.rs", "*.toml"]
exclude_patterns = ["target", "node_modules"]
line_numbers = true
absolute_path = false
full_directory_tree = false
output_format = "markdown"
sort_method = "name_asc"
encoding = "cl100k"
token_format = "format"
diff_enabled = true
diff_branches = ["main", "feature-x"]
log_branches = ["v1.0.0", "v1.1.0"]
template_name = "default"
template_str = ""
token_map_enabled = true
max_file_size = 2048

[user_variables]
project = "code2prompt"
author = "ODAncona"

[processors.ipynb]
max_code_cells = 10
include_outputs = true
include_markdown = false
"#;

    use code2prompt_core::configuration::TomlConfig;
    let config = TomlConfig::from_toml_str(toml_content).expect("Should parse TOML config");

    assert_eq!(
        config.default_output,
        code2prompt_core::configuration::OutputDestination::Clipboard
    );
    assert_eq!(config.path, Some("./src".to_string()));
    assert_eq!(config.include_patterns, vec!["*.rs", "*.toml"]);
    assert_eq!(config.exclude_patterns, vec!["target", "node_modules"]);
    assert!(config.line_numbers);
    assert!(!config.absolute_path);
    assert!(!config.full_directory_tree);
    assert_eq!(config.output_format, Some(OutputFormat::Markdown));
    assert_eq!(config.sort_method, Some(FileSortMethod::NameAsc));
    assert_eq!(
        config.encoding,
        Some(code2prompt_core::tokenizer::TokenizerType::Cl100kBase)
    );
    assert_eq!(
        config.token_format,
        Some(code2prompt_core::tokenizer::TokenFormat::Format)
    );
    assert!(config.diff_enabled);
    assert_eq!(
        config.diff_branches,
        Some(vec!["main".to_string(), "feature-x".to_string()])
    );
    assert_eq!(
        config.log_branches,
        Some(vec!["v1.0.0".to_string(), "v1.1.0".to_string()])
    );
    assert_eq!(config.template_name, Some("default".to_string()));
    assert!(config.token_map_enabled);
    assert_eq!(
        config.user_variables.get("project"),
        Some(&"code2prompt".to_string())
    );
    assert_eq!(
        config.user_variables.get("author"),
        Some(&"ODAncona".to_string())
    );
    assert_eq!(config.processors.ipynb.max_code_cells, 10);
    assert!(config.processors.ipynb.include_outputs);
    assert!(!config.processors.ipynb.include_markdown);

    let core = config.to_code2prompt_config();
    assert_eq!(core.processors.ipynb.max_code_cells, 10);
    assert!(core.processors.ipynb.include_outputs);
    assert_eq!(config.max_file_size, Some(2048));
    assert_eq!(core.max_file_size, Some(2048));
}

/// Test TOML config export functionality
#[test]
fn test_toml_config_export() {
    use code2prompt_core::configuration::{Code2PromptConfig, export_config_to_toml};

    let config = Code2PromptConfig::builder()
        .path("./test")
        .include_patterns(vec!["*.rs".to_string()])
        .exclude_patterns(vec!["target".to_string()])
        .line_numbers(true)
        .build()
        .unwrap();

    let toml_str = export_config_to_toml(&config).expect("Should export to TOML");

    // Verify the exported TOML contains expected values
    assert!(toml_str.contains("default_output = \"stdout\""));
    assert!(toml_str.contains("path = \"./test\""));
    assert!(toml_str.contains("include_patterns = [\"*.rs\"]"));
    assert!(toml_str.contains("exclude_patterns = [\"target\"]"));
    assert!(toml_str.contains("line_numbers = true"));
    assert!(toml_str.contains("max_file_size = 10485760"));

    let unlimited = Code2PromptConfig::builder()
        .path("./test")
        .max_file_size(None)
        .build()
        .unwrap();
    let unlimited_toml = export_config_to_toml(&unlimited).expect("Should export unlimited config");
    assert!(unlimited_toml.contains("max_file_size = 0"));
    let parsed = code2prompt_core::configuration::TomlConfig::from_toml_str(&unlimited_toml)
        .expect("Should parse exported TOML");
    assert_eq!(parsed.to_code2prompt_config().max_file_size, None);

    let zero_cap = Code2PromptConfig::builder()
        .path("./test")
        .max_file_size(Some(0))
        .build()
        .unwrap();
    let err = export_config_to_toml(&zero_cap)
        .expect_err("Should reject max_file_size = Some(0) that TOML cannot represent");
    assert!(err.to_string().contains("Some(0)"));
}

/// Test local config file loading
#[test]
fn test_local_config_file_loading() {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    let config_path = temp_dir.path().join(".c2pconfig");

    let toml_content = r#"
default_output = "stdout"
include_patterns = ["*.rs"]
line_numbers = true
"#;

    fs::write(&config_path, toml_content).expect("Should write config file");

    fs::write(temp_dir.path().join("main.rs"), "fn main() {}").unwrap();
    fs::write(temp_dir.path().join("other.py"), "print('excluded')").unwrap();

    // Only the child should change directories. Parallel tests share the parent's cwd.
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(".")
        .assert()
        .success()
        .stdout(contains("1 | fn main() {}"))
        .stdout(contains("print('excluded')").not());
}

/// Test that `[processors.ipynb]` settings reach the CLI session
#[test]
fn test_local_config_processor_settings_applied() {
    let temp_dir = TempDir::new().expect("Should create temp dir");

    let toml_content = r#"
default_output = "stdout"
include_patterns = ["*.ipynb"]

[processors.ipynb]
max_code_cells = 1
"#;
    fs::write(temp_dir.path().join(".c2pconfig"), toml_content).expect("Should write config file");

    let notebook = r#"{"cells": [
        {"cell_type": "code", "source": ["first_cell = 1"]},
        {"cell_type": "code", "source": ["second_cell = 2"]}
    ]}"#;
    fs::write(temp_dir.path().join("nb.ipynb"), notebook).expect("Should write notebook");

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(".")
        .assert()
        .success()
        .stdout(contains("first_cell = 1"))
        .stdout(contains("second_cell = 2").not())
        .stdout(contains("1 more code cells omitted"));
}

/// Test new Unix-style default behavior (stdout)
#[test]
fn test_unix_style_default_stdout() {
    let temp_dir = TempDir::new().expect("Should create temp dir");

    // Create a test.py file with expected content
    fs::write(temp_dir.path().join("test.py"), "print('Hello, World!')")
        .expect("Should write test file");

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(temp_dir.path())
        .assert()
        .success()
        .stdout(contains("test.py"))
        .stdout(contains("print('Hello, World!')"));
}

/// Test new clipboard flag
#[test]
fn test_clipboard_flag() {
    let test_env = StdoutTestEnv::new();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(test_env.path())
        .arg(".")
        .arg("-c") // New clipboard flag
        .assert()
        .success()
        // Should not output to stdout when using clipboard
        .stdout(contains("test.py").not());
}

/// Test that CLI args override config files
#[test]
fn test_cli_args_override_config() {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    let config_path = temp_dir.path().join(".c2pconfig");

    // Create a config that would normally exclude .py files
    let toml_content = r#"
default_output = "clipboard"
exclude_patterns = ["*.py"]
"#;

    fs::write(&config_path, toml_content).expect("Should write config file");
    fs::write(temp_dir.path().join("test.py"), "print('Hello')").expect("Should write test file");

    // CLI args should override config - include .py files despite config
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(".")
        .arg("-i")
        .arg("*.py") // CLI override
        .arg("-O")
        .arg("-") // Force output to stdout to see the result
        .assert()
        .success()
        .stdout(contains("test.py"))
        .stdout(contains("print('Hello')"));
}

/// Writes a config whose `path` points at `configured/`, next to a sibling `requested/` dir
fn setup_path_precedence_dir() -> TempDir {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    let toml_content = r#"
default_output = "stdout"
path = "configured"
"#;
    fs::write(temp_dir.path().join(".c2pconfig"), toml_content).expect("Should write config file");

    for (dir, file) in [
        ("configured", "config_only.txt"),
        ("requested", "requested_only.txt"),
    ] {
        let dir_path = temp_dir.path().join(dir);
        fs::create_dir(&dir_path).expect("Should create dir");
        fs::write(dir_path.join(file), "content").expect("Should write test file");
    }
    temp_dir
}

/// Test that an explicit CLI path overrides the configured `path`
#[test]
fn test_cli_path_overrides_config_path() {
    let temp_dir = setup_path_precedence_dir();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg("requested")
        .arg("-O")
        .arg("-")
        .assert()
        .success()
        .stdout(contains("requested_only.txt"))
        .stdout(contains("config_only.txt").not());
}

/// Test that the configured `path` is used when no CLI path is given
#[test]
fn test_config_path_used_without_cli_path() {
    let temp_dir = setup_path_precedence_dir();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg("-O")
        .arg("-")
        .assert()
        .success()
        .stdout(contains("config_only.txt"))
        .stdout(contains("requested_only.txt").not());
}

#[test]
fn test_explicit_dot_overrides_config_path() {
    let temp_dir = setup_path_precedence_dir();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(".")
        .arg("-O")
        .arg("-")
        .assert()
        .success()
        .stdout(contains("requested_only.txt"))
        .stdout(contains("config_only.txt"));
}

/// Test configuration info messages
#[test]
fn test_config_info_messages() {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    let config_path = temp_dir.path().join(".c2pconfig");

    let toml_content = r#"
default_output = "stdout"
"#;

    fs::write(&config_path, toml_content).expect("Should write config file");
    fs::write(temp_dir.path().join("test.txt"), "content").expect("Should write test file");

    // Run with the temp directory as argument and set current directory for the command
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(".")
        .assert()
        .success()
        .stderr(contains("[i] Using config from:"));
}

/// Test default configuration message
#[test]
fn test_default_config_message() {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    fs::write(temp_dir.path().join("test.txt"), "content").expect("Should write test file");

    // Run with the temp directory as argument and set current directory for the command
    // No config file exists, so it should use default configuration
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(temp_dir.path())
        .arg(".")
        .assert()
        .success()
        .stderr(contains("[i] Using default configuration"));
}

/// Test CLI args message - now CLI args are applied on top of config
#[test]
fn test_cli_args_message() {
    let test_env = StdoutTestEnv::new();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.current_dir(test_env.path())
        .arg(".")
        .arg("-i")
        .arg("*.py")
        .assert()
        .success()
        .stderr(contains("[i] Using default configuration")); // Now always loads config first
}

#[test]
fn test_cli_max_file_size_overrides_config_and_zero_disables() {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    fs::write(
        temp_dir.path().join(".c2pconfig"),
        "default_output = \"stdout\"\nmax_file_size = 4\n",
    )
    .expect("Should write config file");
    fs::write(temp_dir.path().join("tiny.txt"), "aaaa").expect("Should write tiny file");
    fs::write(temp_dir.path().join("bigger.txt"), "bbbbb").expect("Should write bigger file");

    // Config limit (4 bytes) keeps tiny.txt and skips bigger.txt
    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(temp_dir.path())
        .arg(".")
        .assert()
        .success()
        .stdout(contains("aaaa"))
        .stdout(contains("bbbbb").not());

    // CLI override (5 bytes) includes both
    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(temp_dir.path())
        .arg(".")
        .arg("--max-file-size")
        .arg("5")
        .assert()
        .success()
        .stdout(contains("aaaa"))
        .stdout(contains("bbbbb"));

    // CLI 0 disables the limit and includes bigger.txt even with config max_file_size = 4
    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(temp_dir.path())
        .arg(".")
        .arg("--max-file-size")
        .arg("0")
        .assert()
        .success()
        .stdout(contains("aaaa"))
        .stdout(contains("bbbbb"));
}

#[test]
fn test_cli_warns_on_stderr_when_oversized_files_skipped_unless_quiet() {
    let temp_dir = TempDir::new().expect("Should create temp dir");
    fs::write(temp_dir.path().join("tiny.txt"), "aaaa").expect("Should write tiny file");
    fs::write(temp_dir.path().join("big1.txt"), "12345").expect("Should write big1");
    fs::write(temp_dir.path().join("big2.txt"), "123456").expect("Should write big2");

    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(temp_dir.path())
        .arg(".")
        .arg("--max-file-size")
        .arg("4")
        .assert()
        .success()
        .stdout(contains("aaaa"))
        .stdout(contains("12345").not())
        .stdout(contains("Skipped").not())
        .stderr(contains(
            "Skipped 2 files exceeding the 4 bytes size limit. Use --max-file-size to override.",
        ));

    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(temp_dir.path())
        .arg(".")
        .arg("--max-file-size")
        .arg("4")
        .arg("--quiet")
        .assert()
        .success()
        .stdout(contains("aaaa"))
        .stdout(contains("12345").not())
        .stderr(contains("Skipped").not());
}

#[test]
fn file_default_requires_an_output_path() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(".c2pconfig"), "default_output = \"file\"\n").unwrap();
    fs::write(dir.path().join("note.txt"), "sample content").unwrap();

    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(dir.path())
        .arg(".")
        .assert()
        .failure()
        .stderr(contains("-O FILE"));

    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(dir.path())
        .args([".", "-O", "-"])
        .assert()
        .success()
        .stdout(contains("sample content"));

    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(dir.path())
        .args([".", "-O", "prompt.md"])
        .assert()
        .success();
    let prompt = fs::read_to_string(dir.path().join("prompt.md")).unwrap();
    assert!(prompt.contains("sample content"));
}
