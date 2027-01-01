use super::fixtures::{base_config, simple_dir_structure};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn relative_by_default(simple_dir_structure: TempDir) {
    let config = base_config(simple_dir_structure.path());
    let (_, files) = traverse_directory(&config, None).unwrap();

    // Paths should be relative by default, with `/` on every platform
    let mut paths: Vec<_> = files.iter().map(|file| file.path.as_str()).collect();
    paths.sort_unstable();
    assert_eq!(
        paths,
        ["file1.txt", "subdir/file2.txt", "subdir/nested/file3.txt"]
    );
}

#[rstest]
fn absolute_when_enabled(simple_dir_structure: TempDir) {
    let config = Code2PromptConfig::builder()
        .path(simple_dir_structure.path().to_path_buf())
        .absolute_path(true)
        .build()
        .unwrap();

    let (_, files) = traverse_directory(&config, None).unwrap();

    // Paths should be absolute when enabled
    let abs_path = simple_dir_structure.path().canonicalize().unwrap();
    assert!(
        files
            .iter()
            .all(|file| file.path.starts_with(abs_path.to_str().unwrap()))
    );
}

#[rstest]
fn file_as_root_keeps_its_name(simple_dir_structure: TempDir) {
    let root = simple_dir_structure.path().join("subdir/file2.txt");
    let (tree_str, files) = traverse_directory(&base_config(&root), None).unwrap();

    assert_eq!(tree_str.trim(), "file2.txt");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "file2.txt");
    assert_eq!(files[0].code, "Content 2");
}

#[rstest]
fn file_as_root_is_absolute_when_enabled(simple_dir_structure: TempDir) {
    let root = simple_dir_structure.path().join("subdir/file2.txt");
    let mut config = base_config(&root);
    config.absolute_path = true;
    let (_, files) = traverse_directory(&config, None).unwrap();

    assert_eq!(files.len(), 1);
    assert_eq!(
        files[0].path,
        root.canonicalize().unwrap().to_str().unwrap()
    );
}
