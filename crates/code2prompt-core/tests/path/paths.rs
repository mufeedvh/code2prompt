use super::fixtures::{base_config, simple_dir_structure};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn relative_by_default(simple_dir_structure: TempDir) {
    let config = base_config(simple_dir_structure.path());
    let (_, files) = traverse_directory(&config, None).unwrap();

    // Paths should be relative by default
    assert!(files.iter().all(|file| !file.path.starts_with('/')));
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
