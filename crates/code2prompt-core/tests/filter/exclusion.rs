use super::fixtures::{assert_inclusion, base_path, project_dir};
use code2prompt_core::filter::{build_globset, should_include_file};
use rstest::rstest;
use std::path::Path;
use tempfile::TempDir;

#[rstest]
fn path() {
    let path = Path::new("src/main.rs");
    let include_patterns = build_globset(&[]);
    let exclude_patterns = build_globset(&["*.rs".to_string()]);
    assert!(!should_include_file(
        path,
        &include_patterns,
        &exclude_patterns
    ));
}

#[rstest]
fn by_filename(project_dir: TempDir) {
    let base_path = base_path(&project_dir);
    let include_patterns = vec![];
    let exclude_patterns = vec!["default_template.hbs".to_string()];

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        &[],
        &["src/default_template.hbs"],
    );
}

#[rstest]
fn path_patterns(project_dir: TempDir) {
    let base_path = base_path(&project_dir);
    let include_patterns = vec![];
    let exclude_patterns = vec!["lowercase/{*.txt,*.py}".to_string()];

    let expected_included = &[
        "uppercase/QUX.txt",
        "uppercase/CORGE.txt",
        "uppercase/GRAULT.txt",
        ".secret/secret.txt",
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
    ];

    let expected_excluded = &[
        "lowercase/qux.txt",
        "lowercase/corge.txt",
        "lowercase/grault.txt",
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
    ];

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        expected_included,
        expected_excluded,
    );
}

#[rstest]
fn folders(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns: Vec<String> = vec![]; // include everything by default
    let exclude_patterns = vec!["**/lowercase/**".to_string()];

    let expected_included = &[
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
        "uppercase/QUX.txt",
        "uppercase/CORGE.txt",
        "uppercase/GRAULT.txt",
        ".secret/secret.txt",
    ];

    let expected_excluded = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
        "lowercase/qux.txt",
        "lowercase/corge.txt",
        "lowercase/grault.txt",
    ];

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        expected_included,
        expected_excluded,
    );
}

#[rstest]
fn files(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns: Vec<String> = vec![]; // include everything by default
    let exclude_patterns = vec!["**/foo.py".to_string(), "**/bar.py".to_string()];

    let expected_included = &[
        "lowercase/baz.py",
        "lowercase/qux.txt",
        "lowercase/corge.txt",
        "lowercase/grault.txt",
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
        "uppercase/QUX.txt",
        "uppercase/CORGE.txt",
        "uppercase/GRAULT.txt",
        ".secret/secret.txt",
    ];

    let expected_excluded = &["lowercase/foo.py", "lowercase/bar.py"];

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        expected_included,
        expected_excluded,
    );
}

#[rstest]
fn patterns(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns: Vec<String> = vec![]; // include everything by default
    let exclude_patterns = vec!["*.txt".to_string()];

    let expected_included = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
    ];

    let expected_excluded = &[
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
        expected_excluded,
    );
}
