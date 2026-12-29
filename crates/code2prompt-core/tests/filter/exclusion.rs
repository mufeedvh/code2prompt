use super::fixtures::{FILES, PYTHON, assert_selection};
use rstest::rstest;

#[rstest]
#[case::path("*.rs", "src/main.rs")]
#[case::by_filename("default_template.hbs", "src/default_template.hbs")]
fn single_file(#[case] pattern: &str, #[case] path: &str) {
    assert_selection(&[path], &[], &[pattern], &[]);
}

#[rstest]
#[case::path_patterns("lowercase/{*.txt,*.py}")]
#[case::folders("**/lowercase/**")]
#[case::folder_name("lowercase")]
fn skips_lowercase_folder(#[case] pattern: &str) {
    let expected = &[
        "uppercase/FOO.py",
        "uppercase/BAR.py",
        "uppercase/BAZ.py",
        "uppercase/QUX.txt",
        "uppercase/CORGE.txt",
        "uppercase/GRAULT.txt",
        ".secret/secret.txt",
    ];
    assert_selection(FILES, &[], &[pattern], expected);
}

#[test]
fn files() {
    let expected = &[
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
    assert_selection(FILES, &[], &["**/foo.py", "**/bar.py"], expected);
}

#[test]
fn patterns() {
    assert_selection(FILES, &[], &["*.txt"], PYTHON);
}
