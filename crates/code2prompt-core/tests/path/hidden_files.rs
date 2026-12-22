use super::fixtures::{base_config, file_exists, simple_dir_structure};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use std::fs;
use tempfile::TempDir;

#[rstest]
fn excluded_by_default(simple_dir_structure: TempDir) {
    // Add a hidden file
    fs::write(simple_dir_structure.path().join(".hidden"), "secret").unwrap();

    let config = base_config(simple_dir_structure.path());
    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    // Hidden file should not appear
    assert!(!tree_str.contains(".hidden"));
    assert!(!file_exists(&files, ".hidden"));
}

#[rstest]
fn included_when_enabled(simple_dir_structure: TempDir) {
    // Add a hidden file
    fs::write(simple_dir_structure.path().join(".hidden"), "secret").unwrap();

    let config = Code2PromptConfig::builder()
        .path(simple_dir_structure.path().to_path_buf())
        .hidden(true)
        .build()
        .unwrap();

    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    // Hidden file should appear
    assert!(tree_str.contains(".hidden"));
    assert!(file_exists(&files, ".hidden"));
}
