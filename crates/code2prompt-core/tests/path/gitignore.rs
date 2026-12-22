use super::fixtures::{file_exists, git_repo_with_files};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn respected_by_default(git_repo_with_files: TempDir) {
    let config = Code2PromptConfig::builder()
        .path(git_repo_with_files.path().to_path_buf())
        .no_ignore(false) // Respect .gitignore
        .build()
        .unwrap();

    let (_, files) = traverse_directory(&config, None).unwrap();

    // Verify target/ files are excluded
    assert!(!file_exists(&files, "target/debug/app"));

    // Verify non-ignored files are included
    assert!(file_exists(&files, "src/main.rs"));
    assert!(file_exists(&files, "README.md"));
}

#[rstest]
fn ignored_when_disabled(git_repo_with_files: TempDir) {
    let config = Code2PromptConfig::builder()
        .path(git_repo_with_files.path().to_path_buf())
        .no_ignore(true)
        .build()
        .unwrap();

    let (_, files) = traverse_directory(&config, None).unwrap();

    assert!(file_exists(&files, "src/main.rs"));
    assert!(file_exists(&files, "README.md"));
    assert!(file_exists(&files, "target/debug/app"));
}
