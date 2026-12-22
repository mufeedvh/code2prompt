use super::fixtures::{assert_inclusion, base_path, project_dir};
use rstest::rstest;
use std::path::Path;
use tempfile::TempDir;

#[rstest]
fn first_item(project_dir: TempDir) {
    let base_path: &Path = base_path(&project_dir);
    let include_patterns = vec!["lowercase/{foo.py,bar.py,baz.py}".to_string()];
    let exclude_patterns = vec!["lowercase/{qux.py,corge.py,grault.py}".to_string()];

    let expected_included = &["foo.py", "bar.py", "baz.py"]
        .iter()
        .map(|f| format!("lowercase/{}", f))
        .collect::<Vec<_>>();

    let expected_excluded = &["qux.txt", "corge.txt", "grault.txt"]
        .iter()
        .map(|f| format!("lowercase/{}", f))
        .collect::<Vec<_>>();

    // Conversion pour utiliser avec assert_inclusion
    let expected_included: Vec<&str> = expected_included.iter().map(|s| s.as_str()).collect();
    let expected_excluded: Vec<&str> = expected_excluded.iter().map(|s| s.as_str()).collect();

    assert_inclusion(
        base_path,
        &include_patterns,
        &exclude_patterns,
        &expected_included,
        &expected_excluded,
    );
}

#[rstest]
fn multiple_patterns(project_dir: TempDir) {
    let base_path: &Path = base_path(&project_dir);

    let include_patterns = vec![
        "lowercase/{foo,bar,baz}.py".to_string(),
        "uppercase/{FOO,BAR,BAZ}.py".to_string(),
    ];
    let exclude_patterns = vec![];

    // Explicitly list what should be included
    let expected_included = &[
        "lowercase/foo.py",
        "lowercase/bar.py",
        "lowercase/baz.py",
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
    ];

    // Explicitly list what should be excluded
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
