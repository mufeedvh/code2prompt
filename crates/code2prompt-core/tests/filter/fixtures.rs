use code2prompt_core::filter::{build_globset, should_include_file};
use rstest::*;
use std::path::Path;
use tempfile::{TempDir, tempdir};

#[fixture]
pub(super) fn project_dir() -> TempDir {
    let dir = tempdir().expect("Failed to create temp dir");
    let lowercase_dir = dir.path().join("lowercase");
    let uppercase_dir = dir.path().join("uppercase");
    let secret_dir = dir.path().join(".secret");
    std::fs::create_dir_all(&lowercase_dir).expect("Failed to create lowercase directory");
    std::fs::create_dir_all(&uppercase_dir).expect("Failed to create uppercase directory");
    std::fs::create_dir_all(&secret_dir).expect("Failed to create secret directory");

    let files = vec![
        ("lowercase/foo.py", "content foo.py"),
        ("lowercase/bar.py", "content bar.py"),
        ("lowercase/baz.py", "content baz.py"),
        ("lowercase/qux.txt", "content qux.txt"),
        ("lowercase/corge.txt", "content corge.txt"),
        ("lowercase/grault.txt", "content grault.txt"),
        ("uppercase/FOO.py", "CONTENT FOO.PY"),
        ("uppercase/BAR.py", "CONTENT BAR.PY"),
        ("uppercase/BAZ.py", "CONTENT BAZ.PY"),
        ("uppercase/QUX.txt", "CONTENT QUX.TXT"),
        ("uppercase/CORGE.txt", "CONTENT CORGE.TXT"),
        ("uppercase/GRAULT.txt", "CONTENT GRAULT.TXT"),
        (".secret/secret.txt", "SECRET"),
    ];

    for (file_path, content) in files {
        let path = dir.path().join(file_path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    dir
}

pub(super) fn base_path(project_dir: &TempDir) -> &Path {
    project_dir.path()
}

pub(super) fn assert_inclusion(
    base_path: &Path,
    include_patterns: &[String],
    exclude_patterns: &[String],
    expected_included: &[&str],
    expected_excluded: &[&str],
) {
    let include_globset = build_globset(include_patterns);
    let exclude_globset = build_globset(exclude_patterns);

    for file in expected_included {
        let path = base_path.join(file);
        let relative_path = path.strip_prefix(base_path).unwrap();
        assert!(
            should_include_file(relative_path, &include_globset, &exclude_globset),
            "File {} should be included",
            file
        );
    }

    for file in expected_excluded {
        let path = base_path.join(file);
        let relative_path = path.strip_prefix(base_path).unwrap();
        assert!(
            !should_include_file(relative_path, &include_globset, &exclude_globset),
            "File {} should be excluded",
            file
        );
    }
}
