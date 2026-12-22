use super::fixtures::{FILES, PYTHON, assert_selection};

#[test]
fn first_item() {
    assert_selection(
        FILES,
        &["lowercase/{foo.py,bar.py,baz.py}"],
        &["lowercase/{qux.py,corge.py,grault.py}"],
        &["lowercase/foo.py", "lowercase/bar.py", "lowercase/baz.py"],
    );
}

#[test]
fn multiple_patterns() {
    assert_selection(
        FILES,
        &["lowercase/{foo,bar,baz}.py", "uppercase/{FOO,BAR,BAZ}.py"],
        &[],
        PYTHON,
    );
}
