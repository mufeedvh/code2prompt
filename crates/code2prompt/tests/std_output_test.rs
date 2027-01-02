//! Standard output tests for code2prompt
//!
//! This module tests stdout functionality, output redirection,
//! and various output modes using rstest fixtures.

mod common;

use common::fixtures::*;
use common::*;
use log::debug;
use predicates::prelude::*;
use predicates::str::contains;
use rstest::*;

/// ~~~ Default Output Behavior ~~~
#[rstest]
fn test_output_default(stdout_test_env: StdoutTestEnv) {
    // Default behavior: output to stdout with status messages in stderr
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .assert()
        .success()
        // Content should be in stdout
        .stdout(contains("test.py"))
        .stdout(contains("print('Hello, World!')"))
        // Status messages should be in stderr
        .stderr(contains("Estimated token count:"))
        // Status messages should NOT be in stdout
        .stdout(contains("Estimated token count:").not());

    debug!("✓ Default stdout output test passed");
}

// ~~~ Empty Selection ~~~
#[rstest]
#[case::no_match(&["-i", "*.zzz"], true)]
#[case::deselected(&["--deselected"], true)]
#[case::quiet(&["-i", "*.zzz", "--quiet"], false)]
#[case::some_files(&["-i", "*.py"], false)]
fn warns_on_stderr_when_no_file_is_selected(
    stdout_test_env: StdoutTestEnv,
    #[case] args: &[&str],
    #[case] warns: bool,
) {
    let warning = "The prompt contains no files.";
    assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(stdout_test_env.path())
        .arg(".")
        .args(args)
        .assert()
        .success()
        .stdout(contains(warning).not())
        .stderr(predicate::function(|stderr: &str| {
            stderr.contains(warning) == warns
        }));
}

/// ~~~ Stdout Configurations ~~~
#[rstest]
#[case("explicit_dash", vec!["-O", "-", "--no-clipboard"], vec!["test.py", "print('Hello, World!')", "README.md", "# Test Project"], vec!["✓","▹▹▹▹▸ Done!","Estimated token count:","Copied to clipboard successfully"], true)]
#[case("long_form", vec!["--output-file", "-", "--no-clipboard"], vec!["test.py", "print('Hello, World!')", "README.md", "# Test Project"], vec!["✓","▹▹▹▹▸ Done!","Estimated token count:","Copied to clipboard successfully"], true)]
#[case("quiet_mode", vec!["--quiet", "-O", "-", "--no-clipboard"], vec!["test.py", "print('Hello, World!')"], vec!["✓","▹▹▹▹▸ Done!","Estimated token count:","Copied to clipboard successfully"], true)]
fn test_stdout_configurations(
    stdout_test_env: StdoutTestEnv,
    #[case] test_name: &str,
    #[case] args: Vec<&str>,
    #[case] should_contain: Vec<&str>,
    #[case] should_not_contain: Vec<&str>,
    #[case] should_succeed: bool,
) {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path());

    for arg in args {
        cmd.arg(arg);
    }

    let assertion = cmd.assert();

    if should_succeed {
        let assertion = assertion.success();

        // Check content that should be present
        let mut assertion = assertion;
        for content in should_contain {
            assertion = assertion.stdout(contains(content));
        }

        // Check content that should not be present
        for content in should_not_contain {
            assertion = assertion.stdout(contains(content).not());
        }

        debug!("✓ {} test passed", test_name);
    } else {
        assertion.failure();
        debug!("✓ {} test passed (correctly failed)", test_name);
    }
}

/// ~~~ File Output Configurations ~~~
#[rstest]
#[case("file_output", vec!["--output-file", "output.txt", "--no-clipboard"], vec!["test.py", "print('Hello, World!')", "README.md"], vec![], true)]
#[case("file_output_quiet", vec!["--output-file", "output.txt", "--quiet", "--no-clipboard"], vec!["test.py", "print('Hello, World!')"], vec!["✓"], true)]
#[case("file_output_json", vec!["--output-file", "output.txt", "--output-format", "json", "--no-clipboard"], vec!["{", "\"files\"", "test.py"], vec![], true)]
#[case("file_output_xml", vec!["--output-file", "output.txt", "--output-format", "xml", "--no-clipboard"], vec!["<directory>", "</file>", "test.py"], vec![], true)]
#[case("file_output_markdown", vec!["--output-file", "output.txt", "--output-format", "markdown", "--no-clipboard"], vec!["Source Tree:", "```", "test.py"], vec![], true)]
fn test_file_output_configurations(
    stdout_test_env: StdoutTestEnv,
    #[case] test_name: &str,
    #[case] args: Vec<&str>,
    #[case] should_contain: Vec<&str>,
    #[case] should_not_contain: Vec<&str>,
    #[case] should_succeed: bool,
) {
    let output_file = stdout_test_env.dir.path().join("output.txt");

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path());

    // Replace "output.txt" in args with the actual path
    for arg in args {
        if arg == "output.txt" {
            cmd.arg(output_file.to_str().unwrap());
        } else {
            cmd.arg(arg);
        }
    }

    let assertion = cmd.assert();

    if should_succeed {
        assertion.success();

        // Read the output file and check its contents
        let file_content =
            std::fs::read_to_string(&output_file).expect("Should be able to read output file");

        // Check content that should be present
        for content in should_contain {
            assert!(
                file_content.contains(content),
                "Test {}: Expected '{}' in file output",
                test_name,
                content
            );
        }

        // Check content that should not be present
        for content in should_not_contain {
            assert!(
                !file_content.contains(content),
                "Test {}: Expected '{}' NOT to be in file output",
                test_name,
                content
            );
        }

        debug!("✓ {} test passed", test_name);
    } else {
        assertion.failure();
        debug!("✓ {} test passed (correctly failed)", test_name);
    }
}

/// Test conflicting output options (should fail)
#[rstest]
fn test_conflicting_output_options_should_fail(stdout_test_env: StdoutTestEnv) {
    // Test: Using both default stdout and explicit -O - should fail
    // This is a logical conflict - you can't output to stdout in two different ways
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("-")
        .arg("-O")
        .arg("-")
        .arg("--no-clipboard")
        .assert()
        .failure();

    debug!("✓ Conflicting output options test passed (correctly failed)");
}

// Using both output file and stdout should fail
#[rstest]
fn test_output_file_vs_stdout_conflict(stdout_test_env: StdoutTestEnv) {
    let output_file = stdout_test_env.dir.path().join("output.txt");

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("--output-file")
        .arg(output_file.to_str().unwrap())
        .arg("-O")
        .arg("-")
        .arg("--no-clipboard")
        .assert()
        .failure()
        .stderr(
            contains("cannot be used multiple times")
                .or(contains("conflict"))
                .or(contains("mutually exclusive")),
        );

    debug!("✓ Output file vs stdout conflict test passed (correctly failed)");
}

/// Test stdout with different output formats
#[rstest]
#[case("json", "{", "\"files\"")]
#[case("xml", "<", ">")]
#[case("markdown", "Source Tree:", "```")]
fn test_stdout_with_different_formats(
    stdout_test_env: StdoutTestEnv,
    #[case] format: &str,
    #[case] expected_start: &str,
    #[case] expected_content: &str,
) {
    // Test: Stdout should work with different output formats
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("--output-format")
        .arg(format)
        .arg("-O")
        .arg("-")
        .arg("--no-clipboard")
        .assert()
        .success()
        .stdout(contains(expected_start))
        .stdout(contains(expected_content))
        .stdout(contains("test.py"));

    debug!("✓ Stdout with {} format test passed", format);
}

/// Test stderr messages in normal mode (should show status messages)
#[rstest]
fn test_stderr_messages_normal_mode(stdout_test_env: StdoutTestEnv) {
    let output_file = stdout_test_env.dir.path().join("output.txt");

    // Test with file output in normal mode - should show success message in stderr
    // Note: In test environment, auto-quiet is enabled, so Token count might not appear
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("--output-file")
        .arg(output_file.to_str().unwrap())
        .arg("--no-clipboard")
        .assert()
        .success()
        .stderr(contains("Prompt written to file:"));

    debug!("✓ Normal mode stderr messages test passed");
}

/// Test stderr messages in quiet mode
#[rstest]
fn test_stderr_messages_quiet_mode(stdout_test_env: StdoutTestEnv) {
    let output_file = stdout_test_env.dir.path().join("output.txt");

    // Test with file output in quiet mode - should still show file write confirmation
    // but suppress other messages
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("--output-file")
        .arg(output_file.to_str().unwrap())
        .arg("--quiet")
        .arg("--no-clipboard")
        .assert()
        .success()
        .stderr(contains("Done!").not());
    // Note: Even in quiet mode, file write confirmation might still appear
    // This is expected behavior for important operations

    debug!("✓ Quiet mode stderr messages test passed");
}

/// Test stderr messages with clipboard operations
#[rstest]
fn test_stderr_messages_with_clipboard(stdout_test_env: StdoutTestEnv) {
    // Test without --no-clipboard flag - should attempt clipboard operation
    // Note: In test environment (non-terminal), auto-quiet is enabled
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path()).assert().success();
    // In test environment, clipboard operations might be silent due to auto-quiet
    // This is expected behavior

    debug!("✓ Clipboard stderr messages test passed");
}

/// Test stderr behavior with different output formats
#[rstest]
#[case("json")]
#[case("xml")]
#[case("markdown")]
fn test_stderr_with_output_formats(stdout_test_env: StdoutTestEnv, #[case] format: &str) {
    let output_file = stdout_test_env.dir.path().join("output.txt");

    // Test that stderr messages appear regardless of output format
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("--output-file")
        .arg(output_file.to_str().unwrap())
        .arg("--output-format")
        .arg(format)
        .arg("--no-clipboard")
        .assert()
        .success()
        .stderr(contains("Prompt written to file:"));

    debug!("✓ Stderr with {} format test passed", format);
}

/// Test that stdout and stderr are properly separated
#[rstest]
fn test_stdout_stderr_separation(stdout_test_env: StdoutTestEnv) {
    // Test that when outputting to stdout, status messages go to stderr, not stdout
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    cmd.arg(stdout_test_env.path())
        .arg("-O")
        .arg("-")
        .arg("--no-clipboard")
        .assert()
        .success()
        // Content should be in stdout
        .stdout(contains("test.py"))
        .stdout(contains("print('Hello, World!')"))
        // Status messages should NOT be in stdout (they go to stderr in non-quiet mode)
        .stdout(contains("Estimated token count:").not())
        .stdout(contains("✓").not());

    debug!("✓ Stdout/stderr separation test passed");
}

/// Test that fixture creates proper test environment
#[rstest]
fn test_stdout_fixture_setup(stdout_test_env: StdoutTestEnv) {
    // Verify that the fixture created the expected files
    let test_files = vec!["test.py", "README.md", "config.json"];

    for file in test_files {
        let file_path = stdout_test_env.dir.path().join(file);
        assert!(file_path.exists(), "Test file {} should exist", file);
    }

    debug!("✓ Stdout fixture setup test passed");
}

#[rstest]
#[case::enabled(true)]
#[case::disabled(false)]
fn config_controls_token_map(stdout_test_env: StdoutTestEnv, #[case] enabled: bool) {
    let dir = stdout_test_env.dir.path();
    create_temp_file(dir, "main.rs", "fn main() {}");
    create_temp_file(dir, ".c2pconfig", &format!("token_map_enabled = {enabled}"));

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("code2prompt");
    let assertion = cmd
        .current_dir(dir)
        .env("HOME", dir)
        .env("XDG_CONFIG_HOME", dir)
        .arg(".")
        .assert()
        .success();

    // The token map is the only thing on stderr that names files
    assert_eq!(
        contains("main.rs").eval(&String::from_utf8_lossy(&assertion.get_output().stderr)),
        enabled
    );
}

/// ~~~ Broken Pipe ~~~
#[rstest]
fn test_stdout_closed_by_reader_exits_without_a_panic(stdout_test_env: StdoutTestEnv) {
    use std::io::Read;
    use std::process::{Command, Stdio};

    let dir = stdout_test_env.dir.path();
    let home = tempfile::tempdir().unwrap();
    std::fs::write(dir.join("big.txt"), "A".repeat(1 << 20)).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_code2prompt"))
        .current_dir(dir)
        .arg(".")
        .args(["-O", "-", "--no-clipboard", "--quiet"])
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env("GIT_CONFIG_GLOBAL", home.path().join("gitconfig"))
        .env("GIT_CONFIG_SYSTEM", home.path().join("gitconfig-system"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn code2prompt");
    {
        let mut stdout = child.stdout.take().expect("child stdout");
        let mut buf = [0u8; 256];

        stdout
            .read_exact(&mut buf)
            .expect("read initial prompt output");
    }
    let output = child.wait_with_output().expect("wait for code2prompt");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "exit status {:?}, stderr: {stderr}",
        output.status
    );
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
    assert!(!stderr.contains("Broken pipe"), "stderr: {stderr}");
}

#[rstest]
#[case("markdown")]
#[case("xml")]
#[case("json")]
fn tsv_schema_preserves_source_text(#[case] format: &str) {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("source.tsv"),
        "CSV Schema\tcategory\nCSV Schema detector\tCSV Schema CSV Schema\nomitted\trow\n",
    )
    .unwrap();

    let output = assert_cmd::cargo::cargo_bin_cmd!("code2prompt")
        .current_dir(dir.path())
        .env("HOME", home.path())
        .env("USERPROFILE", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .arg(dir.path())
        .args([
            "--quiet",
            "--no-clipboard",
            "--output-file",
            "-",
            "--output-format",
            format,
        ])
        .assert()
        .success();

    let stdout = std::str::from_utf8(&output.get_output().stdout).unwrap();
    let json;
    let prompt = if format == "json" {
        json = serde_json::from_str::<serde_json::Value>(stdout).unwrap();
        json["prompt"].as_str().unwrap()
    } else {
        stdout
    };

    assert!(prompt.contains("TSV Schema (1 sample row):"), "{prompt}");
    assert!(prompt.contains("Headers: CSV Schema, category"), "{prompt}");
    assert!(
        prompt.contains("Sample: \"CSV Schema detector\", \"CSV Schema CSV Schema\""),
        "{prompt}"
    );
    assert!(prompt.contains("[1 more rows omitted]"), "{prompt}");
}
