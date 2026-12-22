use super::fixtures::{base_config, find_file, simple_dir_structure};
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn regular_file(simple_dir_structure: TempDir) {
    let config = base_config(simple_dir_structure.path());
    let (_, files) = traverse_directory(&config, None).unwrap();

    let file = find_file(&files, "file1.txt").expect("missing file1.txt");
    assert!(!file.metadata.is_dir);
    assert!(!file.metadata.is_symlink);
}
