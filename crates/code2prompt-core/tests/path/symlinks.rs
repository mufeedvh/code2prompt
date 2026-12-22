use super::fixtures::{base_config, file_exists, find_file, simple_dir_structure};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use std::fs;
use tempfile::{TempDir, tempdir};

#[rstest]
fn disabled_by_default(simple_dir_structure: TempDir) {
    // Create a symlink to file1.txt
    let link_path = simple_dir_structure.path().join("link_to_file");
    std::os::unix::fs::symlink(simple_dir_structure.path().join("file1.txt"), &link_path).unwrap();

    // Traverse with follow_symlinks=false (default)
    let config = base_config(simple_dir_structure.path());
    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    // 1. Symlink should appear in the tree (it's a directory entry)
    assert!(tree_str.contains("link_to_file"));

    // 2. But its *content* (file1.txt's content) should NOT appear in `files`
    //    because we didn't follow the symlink.
    assert!(!file_exists(&files, "link_to_file"));

    // 3. file1.txt should still exist independently
    assert!(file_exists(&files, "file1.txt"));
}

#[test]
fn skips_external_files_by_default() {
    // Issue #354: a link inside the root to a file outside it
    let outside = tempdir().unwrap();
    let canary = outside.path().join("canary.txt");
    let content = "OUTSIDE_CANARY_SECRET_CONTENT".repeat(512);
    fs::write(&canary, content).unwrap();
    let root = tempdir().unwrap();
    fs::write(root.path().join("inside.txt"), "inside").unwrap();
    std::os::unix::fs::symlink(&canary, root.path().join("link.txt")).unwrap();

    let config = base_config(root.path());
    let (_, files) = traverse_directory(&config, None).unwrap();

    assert!(file_exists(&files, "inside.txt"));
    assert!(!file_exists(&files, "link.txt"));
    assert!(
        files
            .iter()
            .all(|file| !file.code.contains("OUTSIDE_CANARY"))
    );
}

#[test]
fn reads_external_files_when_enabled() {
    let outside = tempdir().unwrap();
    let target = outside.path().join("target.txt");
    fs::write(&target, "FOLLOWED_TARGET_CONTENT").unwrap();
    let root = tempdir().unwrap();
    std::os::unix::fs::symlink(&target, root.path().join("link.txt")).unwrap();

    let config = Code2PromptConfig::builder()
        .path(root.path().to_path_buf())
        .follow_symlinks(true)
        .build()
        .unwrap();
    let (_, files) = traverse_directory(&config, None).unwrap();

    let link = files.iter().find(|file| file.path == "link.txt");
    assert!(link.is_some_and(|file| file.code.contains("FOLLOWED_TARGET_CONTENT")));
}

#[rstest]
fn follow_when_enabled(simple_dir_structure: TempDir) {
    let link_path = simple_dir_structure.path().join("link_to_file");
    std::os::unix::fs::symlink(simple_dir_structure.path().join("file1.txt"), &link_path).unwrap();

    let config = Code2PromptConfig::builder()
        .path(simple_dir_structure.path().to_path_buf())
        .follow_symlinks(true)
        .build()
        .unwrap();

    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    assert!(tree_str.contains("link_to_file"));
    let link = find_file(&files, "link_to_file").expect("missing link_to_file");
    assert_eq!(link.code, "Content 1");
}
