use super::fixtures::{FILES, assert_selection};

#[test]
fn path() {
    assert_selection(&["src/main.rs"], &[], &[], &["src/main.rs"]);
}

#[test]
fn empty_patterns() {
    assert_selection(FILES, &[], &[], FILES);
}
