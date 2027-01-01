use super::fixtures::{base_config, file_exists, simple_dir_structure};
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn basic(simple_dir_structure: TempDir) {
    let config = base_config(simple_dir_structure.path());
    let (tree_str, files) = traverse_directory(&config, None).unwrap();

    // Check tree contains all files
    assert!(tree_str.contains("file1.txt"));
    assert!(tree_str.contains("subdir"));
    assert!(tree_str.contains("file2.txt"));

    // Check files are processed
    assert_eq!(files.len(), 3);
    assert!(file_exists(&files, "file1.txt"));
    assert!(file_exists(&files, "subdir/file2.txt"));
    assert!(file_exists(&files, "subdir/nested/file3.txt"));
}

#[cfg(not(unix))]
#[rstest]
fn accepts_follow_symlinks(simple_dir_structure: TempDir) {
    let config = code2prompt_core::configuration::Code2PromptConfig::builder()
        .path(simple_dir_structure.path())
        .follow_symlinks(true)
        .build()
        .unwrap();

    traverse_directory(&config, None).unwrap();
}

#[cfg(not(feature = "entity-map"))]
#[rstest]
#[case::entity_map(true, false)]
#[case::compress(false, true)]
fn code_map_options_require_entity_map(
    simple_dir_structure: TempDir,
    #[case] entity_map: bool,
    #[case] compress: bool,
) {
    let mut config = base_config(simple_dir_structure.path());
    config.entity_map = entity_map;
    config.compress = compress;
    let err = traverse_directory(&config, None).unwrap_err();
    assert!(err.to_string().contains("entity-map"));
}
