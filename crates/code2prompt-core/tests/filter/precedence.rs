use super::fixtures::{FILES, assert_selection};
use rstest::rstest;

#[rstest]
#[case::file("**/foo.py")]
#[case::folder("**/lowercase/**")]
#[case::extension("*.py")]
fn identical_patterns_exclude_all(#[case] pattern: &str) {
    assert_selection(FILES, &[pattern], &[pattern], &[]);
}

#[test]
fn exclude_wins_over_include() {
    assert_selection(
        FILES,
        &["**/*.py"],
        &["**/uppercase/*"],
        &["lowercase/foo.py", "lowercase/bar.py", "lowercase/baz.py"],
    );
}
