use super::fixtures::{FILES, LOWERCASE, PYTHON, assert_selection};
use rstest::rstest;

#[rstest]
#[case::patterns(&["*.py"], PYTHON)]
#[case::files(&["**/foo.py", "**/bar.py"], &["lowercase/foo.py", "lowercase/bar.py"])]
#[case::folders(&["**/lowercase/**"], LOWERCASE)]
#[case::by_path_pattern(&["lowercase/{*.txt,*.py}"], LOWERCASE)]
fn matches(#[case] patterns: &[&str], #[case] expected: &[&str]) {
    assert_selection(FILES, patterns, &[], expected);
}

#[test]
fn by_filename() {
    let paths = &[
        "src/default_template.hbs",
        "src/filter.rs",
        "src/git.rs",
        "src/lib.rs",
        "src/token.rs",
    ];
    assert_selection(
        paths,
        &["default_template.hbs"],
        &[],
        &["src/default_template.hbs"],
    );
}
