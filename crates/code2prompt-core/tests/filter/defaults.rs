use super::fixtures::{assert_inclusion, base_path, project_dir};
use code2prompt_core::filter::{build_globset, should_include_file};
use rstest::rstest;
use std::path::Path;
use tempfile::TempDir;

#[rstest]
fn path() {
    let path = Path::new("src/main.rs");
    let include_patterns = build_globset(&[]);
    let exclude_patterns = build_globset(&[]);
    assert!(should_include_file(
        path,
        &include_patterns,
        &exclude_patterns
    ));
}

#[rstest]
fn empty_patterns(project_dir: TempDir) {
    let base_path = base_path(&project_dir);
    let include_patterns = vec![];
    let exclude_patterns = vec![];

    let expected_included = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
        "lowercase/qux.txt",
        "lowercase/corge.txt",
        "lowercase/grault.txt",
        "uppercase/QUX.txt",
        "uppercase/CORGE.txt",
        "uppercase/GRAULT.txt",
        ".secret/secret.txt",
    ];

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        expected_included,
        &[],
    );
}
