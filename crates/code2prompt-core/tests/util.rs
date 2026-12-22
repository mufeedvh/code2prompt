mod utf8_bom {
    use code2prompt_core::util::strip_utf8_bom;
    use rstest::rstest;

    #[rstest]
    #[case::strips_prefix(b"\xEF\xBB\xBFHello, world!", b"Hello, world!")]
    #[case::leaves_unprefixed_input_unchanged(b"Hello, world!", b"Hello, world!")]
    #[case::empty_input(b"", b"")]
    #[case::only_bom(b"\xEF\xBB\xBF", b"")]
    fn strip(#[case] input: &[u8], #[case] expected: &[u8]) {
        assert_eq!(strip_utf8_bom(input), expected);
    }
}
