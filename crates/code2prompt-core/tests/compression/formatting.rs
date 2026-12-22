use super::fixtures::{file_code, project, session};
use code2prompt_core::tokenizer::count_tokens;
use code2prompt_core::{Code2PromptConfig, Code2PromptSession};

#[test]
fn line_numbers_keep_original_source_lines() {
    let dir = project();
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_path_buf())
        .compress(true)
        .line_numbers(true)
        .build()
        .unwrap();
    let mut s = Code2PromptSession::new(config);
    s.load_codebase().unwrap();
    let code = file_code(&s, "calc.py");
    assert!(code.contains("   3 | class Calculator:"), "{code}");
    assert!(code.contains("   6 |     def add(self, a, b):"), "{code}");
    // Lines 4 and 7 are elided bodies: the compressed file must not show them.
    assert!(!code.contains("rate = 3"), "{code}");
    assert!(!code.contains("return a + b"), "{code}");
}

#[rstest::rstest]
#[case::plain(false)]
#[case::numbered(true)]
fn token_counts_describe_the_compressed_text(#[case] numbered: bool) {
    let dir = project();
    let mut plain = session(&dir, false);
    plain.config.line_numbers = numbered;
    plain.load_codebase().unwrap();
    let mut compressed = session(&dir, true);
    compressed.config.line_numbers = numbered;
    compressed.load_codebase().unwrap();

    let tok = compressed.config.encoding;
    for f in compressed.data.files.as_ref().unwrap().iter() {
        assert_eq!(f.token_count, count_tokens(&f.code, &tok), "{}", f.path);
    }
    let sum = |s: &Code2PromptSession| -> usize {
        s.data
            .files
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| f.token_count)
            .sum()
    };
    let (full, cut) = (sum(&plain), sum(&compressed));
    assert!(cut < full, "compressed {cut} should be below full {full}");
}

#[test]
fn crlf_preserves_multiline_signatures_and_line_numbers() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("lib.rs"),
        "#[inline]\r\nfn first(\r\n    x: u32,\r\n) {\r\n    secret(x);\r\n}\r\nfn second() {}\r\n",
    )
    .unwrap();
    let mut s = session(&dir, true);
    s.config.line_numbers = true;
    s.load_codebase().unwrap();
    assert_eq!(
        file_code(&s, "lib.rs"),
        "   1 | #[inline]\n   2 | fn first(\n   3 | x: u32,\n   4 | ) {\n     |     …\n   7 | fn second() {\n     |     …\n"
    );
}
