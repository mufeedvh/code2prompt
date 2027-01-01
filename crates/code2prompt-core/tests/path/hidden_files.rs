use super::fixtures::{base_config, file_exists, git_repo_with_files, simple_dir_structure};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::{FileEntry, traverse_directory};
use rstest::rstest;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn has_git_metadata_file(files: &[FileEntry]) -> bool {
    files.iter().any(|file| {
        Path::new(&file.path)
            .components()
            .any(|component| component.as_os_str() == ".git")
    })
}

fn tree_has_git_entry(tree_str: &str) -> bool {
    tree_str
        .lines()
        .any(|line| line.ends_with("── .git") || line == ".git")
}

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

#[rstest]
fn hidden_skips_git_directory_and_keeps_other_hidden_files(git_repo_with_files: TempDir) {
    let root = git_repo_with_files.path();
    fs::create_dir_all(root.join(".github/workflows")).unwrap();
    fs::write(root.join(".github/workflows/ci.yml"), "name: CI\n").unwrap();
    fs::write(root.join(".gitattributes"), "* text=auto\n").unwrap();
    fs::write(root.join(".hidden"), "secret\n").unwrap();

    for full_tree in [false, true] {
        let config = Code2PromptConfig::builder()
            .path(root.to_path_buf())
            .hidden(true)
            .full_directory_tree(full_tree)
            .build()
            .unwrap();

        let (tree_str, files) = traverse_directory(&config, None).unwrap();

        assert!(!has_git_metadata_file(&files), "files: {files:?}");
        assert!(!tree_has_git_entry(&tree_str), "tree:\n{tree_str}");
        assert!(file_exists(&files, ".gitignore"));
        assert!(file_exists(&files, ".gitattributes"));
        assert!(file_exists(&files, ".github/workflows/ci.yml"));
        assert!(file_exists(&files, ".hidden"));
        assert!(file_exists(&files, "src/main.rs"));
    }
}

#[rstest]
fn hidden_skips_git_file_in_worktree_and_submodule(simple_dir_structure: TempDir) {
    let root = simple_dir_structure.path();
    fs::write(root.join(".git"), "gitdir: ../.git/worktrees/wt\n").unwrap();
    fs::create_dir_all(root.join("submod")).unwrap();
    fs::write(root.join("submod/.git"), "gitdir: ../.git/modules/submod\n").unwrap();
    fs::write(root.join("submod/lib.rs"), "pub fn sub() {}\n").unwrap();
    fs::write(root.join(".gitignore"), "target/\n").unwrap();

    let config = Code2PromptConfig::builder()
        .path(root.to_path_buf())
        .hidden(true)
        .build()
        .unwrap();

    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(!has_git_metadata_file(&files), "files: {files:?}");
    assert!(!tree_has_git_entry(&tree_str), "tree:\n{tree_str}");
    assert!(file_exists(&files, ".gitignore"));
    assert!(file_exists(&files, "submod/lib.rs"));
}

#[rstest]
#[case::all("**/*")]
#[case::extension("*.sample")]
#[case::git_prefix(".git*")]
#[case::dot_star(".*")]
fn hidden_skips_git_with_general_include_patterns(
    git_repo_with_files: TempDir,
    #[case] pattern: &str,
) {
    let config = Code2PromptConfig::builder()
        .path(git_repo_with_files.path().to_path_buf())
        .hidden(true)
        .include_patterns(vec![pattern.to_string()])
        .build()
        .unwrap();

    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(!has_git_metadata_file(&files), "pattern={pattern}");
    assert!(
        !tree_has_git_entry(&tree_str),
        "pattern={pattern}\n{tree_str}"
    );
}

#[rstest]
#[case::glob(".git/**")]
#[case::exact_file(".git/HEAD")]
#[case::braces("{.git,src}/**")]
#[case::dot_slash("./.git/**")]
fn explicit_git_include_pattern_selects_git_files(
    git_repo_with_files: TempDir,
    #[case] pattern: &str,
) {
    let config = Code2PromptConfig::builder()
        .path(git_repo_with_files.path().to_path_buf())
        .hidden(true)
        .include_patterns(vec![pattern.to_string()])
        .build()
        .unwrap();

    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(file_exists(&files, ".git/HEAD"), "pattern={pattern}");
    assert!(
        tree_has_git_entry(&tree_str),
        "pattern={pattern}\n{tree_str}"
    );
}

#[rstest]
fn explicit_git_file_include_pattern_selects_git_file(simple_dir_structure: TempDir) {
    let root = simple_dir_structure.path();
    fs::write(root.join(".git"), "gitdir: ../.git/worktrees/wt\n").unwrap();

    let config = Code2PromptConfig::builder()
        .path(root.to_path_buf())
        .hidden(true)
        .include_patterns(vec![".git".to_string()])
        .build()
        .unwrap();

    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(file_exists(&files, ".git"));
    assert!(tree_has_git_entry(&tree_str), "tree:\n{tree_str}");
}

#[rstest]
fn git_directory_as_root_path_is_included(
    git_repo_with_files: TempDir,
    #[values(false, true)] hidden: bool,
) {
    let config = Code2PromptConfig::builder()
        .path(git_repo_with_files.path().join(".git"))
        .hidden(hidden)
        .build()
        .unwrap();

    let (_tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(file_exists(&files, "HEAD"));
    assert!(file_exists(&files, "config"));
}

#[rstest]
fn git_file_as_root_path_is_included(simple_dir_structure: TempDir) {
    let git_file = simple_dir_structure.path().join(".git");
    fs::write(&git_file, "gitdir: ../.git/worktrees/wt\n").unwrap();

    let config = Code2PromptConfig::builder().path(git_file).build().unwrap();

    let (_tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(file_exists(&files, ".git"));
}
