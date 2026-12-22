use super::fixtures::{assert_inclusion, base_path, project_dir};
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn patterns(project_dir: TempDir) {
    let base_path = base_path(&project_dir);
    let include_patterns = vec!["*.py".to_string()];
    let exclude_patterns = vec![];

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

#[rstest]
fn files(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns = vec!["**/foo.py".to_string(), "**/bar.py".to_string()];
    let exclude_patterns = vec![];

    let expected_included = &["lowercase/foo.py", "lowercase/bar.py"];

    let expected_excluded = &[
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

    let include_patterns = vec!["**/lowercase/**".to_string()];
    let exclude_patterns = vec![];

    let expected_included = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
        "lowercase/qux.txt",
        "lowercase/corge.txt",
        "lowercase/grault.txt",
    ];

    let expected_excluded = &[
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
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

#[rstest]
fn by_path_pattern(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns = vec!["lowercase/{*.txt,*.py}".to_string()];
    let exclude_patterns = vec![];

    let expected_included = &[
        "lowercase/qux.txt",
        "lowercase/corge.txt",
        "lowercase/grault.txt",
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
    ];

    let expected_excluded = &[
        "uppercase/QUX.txt",
        "uppercase/CORGE.txt",
        "uppercase/GRAULT.txt",
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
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

#[rstest]
fn by_filename(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns = vec!["default_template.hbs".to_string()];
    let exclude_patterns = vec![];

    let expected_included = &["src/default_template.hbs"];

    let expected_excluded = &["src/filter.rs", "src/git.rs", "src/lib.rs", "src/token.rs"];

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        expected_included,
        expected_excluded,
    );
}
