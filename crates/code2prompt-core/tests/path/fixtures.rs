use code2prompt_core::{
    configuration::Code2PromptConfig,
    path::{EntryMetadata, FileEntry},
};
use git2::Repository;
use rstest::*;
use std::{fs, path::Path};
use tempfile::{TempDir, tempdir};

/// Creates a temporary directory with a git repository and test files
#[fixture]
pub(super) fn git_repo_with_files() -> TempDir {
    let dir = tempdir().expect("Failed to create temp dir");
    let _repo = Repository::init(dir.path()).expect("Failed to init git repo");

    // Create test files, including one in target/
    let files = vec![
        ("src/main.rs", "// Main file"),
        ("target/debug/app", "// Binary in target/"),
        (".gitignore", "target/\n*.log"),
        ("README.md", "# Project Code2prompt"),
    ];

    for (path, content) in files {
        let full_path = dir.path().join(path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create dir");
        }
        fs::write(full_path, content).expect("Failed to write file");
    }
    dir
}

/// Creates a simple directory structure without git
#[fixture]
pub(super) fn simple_dir_structure() -> TempDir {
    let dir = tempdir().expect("Failed to create temp dir");

    let files = vec![
        ("file1.txt", "Content 1"),
        ("subdir/file2.txt", "Content 2"),
        ("subdir/nested/file3.txt", "Content 3"),
    ];

    for (path, content) in files {
        let full_path = dir.path().join(path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create dir");
        }
        fs::write(full_path, content).expect("Failed to write file");
    }

    dir
}

/// Helper to create a basic config for testing
pub(super) fn base_config(path: &Path) -> Code2PromptConfig {
    Code2PromptConfig::builder()
        .path(path.to_path_buf())
        .build()
        .expect("Failed to build config")
}

/// Checks if a file exists in the output
pub(super) fn file_exists(files: &[FileEntry], path: &str) -> bool {
    files.iter().any(|file| file.path.contains(path))
}

/// Gets metadata for a specific file
pub(super) fn get_metadata(files: &[FileEntry], path: &str) -> Option<EntryMetadata> {
    files
        .iter()
        .find(|file| file.path.contains(path))
        .map(|file| file.metadata)
}
