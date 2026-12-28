use super::fixtures::assert_selection;
use code2prompt_core::filter::{FilterEngine, build_globset, should_include_file};
use std::path::Path;

#[cfg(windows)]
#[test]
fn backslash_paths_match_forward_slash_patterns() {
    let included = build_globset(&["lowercase/*.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(should_include_file(
        Path::new(r"lowercase\foo.py"),
        &included,
        &excluded
    ));
}

#[cfg(windows)]
#[test]
fn backslash_patterns_match_forward_slash_paths() {
    let included = build_globset(&[r"lowercase\*.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(should_include_file(
        Path::new("lowercase/foo.py"),
        &included,
        &excluded
    ));
}

#[cfg(windows)]
#[test]
fn backslash_patterns_match_backslash_paths() {
    let included = build_globset(&[r"lowercase\*.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(should_include_file(
        Path::new(r"lowercase\foo.py"),
        &included,
        &excluded
    ));
}

#[cfg(windows)]
#[test]
fn leading_dot_backslash_is_trimmed() {
    let included = build_globset(&[r".\lowercase\*.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(should_include_file(
        Path::new("lowercase/foo.py"),
        &included,
        &excluded
    ));
}

#[cfg(windows)]
#[test]
fn backslash_brace_patterns_expand() {
    let included = build_globset(&[r"lowercase\{foo,bar}.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(should_include_file(
        Path::new(r"lowercase\foo.py"),
        &included,
        &excluded
    ));
    assert!(should_include_file(
        Path::new("lowercase/bar.py"),
        &included,
        &excluded
    ));
    assert!(!should_include_file(
        Path::new("lowercase/baz.py"),
        &included,
        &excluded
    ));
}

#[cfg(windows)]
#[test]
fn leading_dot_backslash_brace_patterns_expand() {
    let included = build_globset(&[r".\lowercase\{foo,bar}.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(should_include_file(
        Path::new(r"lowercase\foo.py"),
        &included,
        &excluded
    ));
    assert!(should_include_file(
        Path::new("lowercase/bar.py"),
        &included,
        &excluded
    ));
    assert!(!should_include_file(
        Path::new("lowercase/baz.py"),
        &included,
        &excluded
    ));
}

#[cfg(windows)]
#[test]
fn filter_engine_is_excluded_handles_backslash_paths() {
    let engine = FilterEngine::new(&[], &[r"lowercase\*.py".to_string()]);
    assert!(engine.is_excluded(Path::new(r"lowercase\foo.py")));
    assert!(engine.is_excluded(Path::new("lowercase/foo.py")));
    assert!(!engine.is_excluded(Path::new(r"uppercase\FOO.py")));
}

#[cfg(windows)]
#[test]
fn backslash_paths_with_include_and_exclude() {
    let paths = &[
        r"lowercase\foo.py",
        r"lowercase\bar.py",
        r"uppercase\FOO.py",
    ];
    assert_selection(
        paths,
        &[r"lowercase\*.py"],
        &[r"lowercase\bar.py"],
        &[r"lowercase\foo.py"],
    );
}

#[cfg(not(windows))]
#[test]
fn backslash_is_not_a_separator() {
    let included = build_globset(&["lowercase/*.py".to_string()]);
    let excluded = build_globset(&[]);
    assert!(!should_include_file(
        Path::new(r"lowercase\foo.py"),
        &included,
        &excluded
    ));

    let included = build_globset(&[r"lowercase\*.py".to_string()]);
    assert!(!should_include_file(
        Path::new("lowercase/foo.py"),
        &included,
        &excluded
    ));
}
