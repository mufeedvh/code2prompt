use code2prompt_core::{configuration::Code2PromptConfig, path::FileEntry};
use git2::Repository;
use rstest::fixture;
use std::{fs, path::Path};
use tempfile::{TempDir, tempdir};

fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (path, content) in files {
        let full_path = root.join(path);
        fs::create_dir_all(full_path.parent().unwrap()).unwrap();
        fs::write(full_path, content).unwrap();
    }
}

#[fixture]
pub(super) fn git_repo_with_files() -> TempDir {
    let dir = tempdir().expect("Failed to create temp dir");
    let _repo = Repository::init(dir.path()).expect("Failed to init git repo");

    write_files(
        dir.path(),
        &[
            ("src/main.rs", "// Main file"),
            ("target/debug/app", "// Binary in target/"),
            (".gitignore", "target/\n*.log"),
            ("README.md", "# Project Code2prompt"),
        ],
    );
    dir
}

#[fixture]
pub(super) fn simple_dir_structure() -> TempDir {
    let dir = tempdir().expect("Failed to create temp dir");

    write_files(
        dir.path(),
        &[
            ("file1.txt", "Content 1"),
            ("subdir/file2.txt", "Content 2"),
            ("subdir/nested/file3.txt", "Content 3"),
        ],
    );
    dir
}

pub(super) fn base_config(path: &Path) -> Code2PromptConfig {
    Code2PromptConfig::builder()
        .path(path.to_path_buf())
        .build()
        .expect("Failed to build config")
}

pub(super) fn find_file<'a>(files: &'a [FileEntry], path: &str) -> Option<&'a FileEntry> {
    files
        .iter()
        .find(|file| Path::new(&file.path) == Path::new(path))
}

pub(super) fn file_exists(files: &[FileEntry], path: &str) -> bool {
    find_file(files, path).is_some()
}
