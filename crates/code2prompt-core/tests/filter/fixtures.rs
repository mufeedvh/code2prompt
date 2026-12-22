use code2prompt_core::filter::{build_globset, should_include_file};
use std::path::Path;

pub(super) const FILES: &[&str] = &[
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

pub(super) const PYTHON: &[&str] = &[
    "lowercase/foo.py",
    "lowercase/bar.py",
    "lowercase/baz.py",
    "uppercase/FOO.py",
    "uppercase/BAR.py",
    "uppercase/BAZ.py",
];

pub(super) const LOWERCASE: &[&str] = &[
    "lowercase/foo.py",
    "lowercase/bar.py",
    "lowercase/baz.py",
    "lowercase/qux.txt",
    "lowercase/corge.txt",
    "lowercase/grault.txt",
];

pub(super) fn assert_selection(
    paths: &[&str],
    include: &[&str],
    exclude: &[&str],
    expected: &[&str],
) {
    let patterns =
        |values: &[&str]| build_globset(&values.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let included = patterns(include);
    let excluded = patterns(exclude);
    let actual: Vec<_> = paths
        .iter()
        .copied()
        .filter(|path| should_include_file(Path::new(path), &included, &excluded))
        .collect();
    assert_eq!(actual, expected, "include {include:?}, exclude {exclude:?}");
}
