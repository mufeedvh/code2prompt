use super::fixtures::{base_config, get_metadata, simple_dir_structure};
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn regular_file(simple_dir_structure: TempDir) {
    let config = base_config(simple_dir_structure.path());
    let (_, files) = traverse_directory(&config, None).unwrap();

    // Check metadata for file1.txt
    if let Some(metadata) = get_metadata(&files, "file1.txt") {
        assert!(!metadata.is_dir);
        assert!(!metadata.is_symlink);
    } else {
        panic!("Metadata not found for file1.txt");
    }
}
