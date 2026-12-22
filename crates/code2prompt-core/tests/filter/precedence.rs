use super::fixtures::{assert_inclusion, base_path, project_dir};
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn conflicting_file(project_dir: TempDir) {
    let base_path = base_path(&project_dir);
    let include_patterns = vec!["**/foo.py".to_string()];
    let exclude_patterns = vec!["**/foo.py".to_string()];

    // Tous les fichiers devraient être exclus (conflit, exclude l'emporte)
    let expected_excluded = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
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
        &[],
        expected_excluded,
    );
}

#[rstest]
fn exclude_wins_over_include(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns = vec!["**/*.py".to_string()];
    let exclude_patterns = vec!["**/uppercase/*".to_string()];

    let expected_included = &["lowercase/foo.py", "lowercase/bar.py", "lowercase/baz.py"];

    let expected_excluded = &[
        "uppercase/FOO.py",   // excluded explicitly
        "lowercase/qux.txt",  // doesn’t match include
        "uppercase/QUX.txt",  // excluded explicitly
        ".secret/secret.txt", // doesn’t match include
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
fn conflicting_folder(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns = vec!["**/lowercase/**".to_string()];
    let exclude_patterns = vec!["**/lowercase/**".to_string()];

    let expected_included: &[&str] = &[]; // nothing should be included

    let expected_excluded = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/qux.txt",
        "lowercase/baz.py",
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
fn conflicting_extension(project_dir: TempDir) {
    let base_path = project_dir.path();

    let include_patterns = vec!["*.py".to_string()];
    let exclude_patterns = vec!["*.py".to_string()];

    let expected_included: &[&str] = &[]; // nothing included

    let expected_excluded = &[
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
        expected_excluded,
    );
}
