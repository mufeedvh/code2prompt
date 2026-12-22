use super::fixtures::simple_dir_structure;
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::traverse_directory;
use rstest::rstest;
use tempfile::TempDir;

#[rstest]
fn file_content_with_line_numbers(simple_dir_structure: TempDir) {
    let config = Code2PromptConfig::builder()
        .path(simple_dir_structure.path().to_path_buf())
        .line_numbers(true)
        .build()
        .unwrap();

    let (_, files) = traverse_directory(&config, None).unwrap();

    // Find file1.txt and check its content
    if let Some(file) = files.iter().find(|f| f.path.contains("file1.txt")) {
        let code = &file.code;
        assert!(code.contains("Content 1"));
        assert!(code.contains("1 |")); // Line numbers should be present
    } else {
        panic!("file1.txt not found in output");
    }
}

#[test]
fn omits_backtick_fences() {
    use code2prompt_core::path::wrap_code_block;
    let result = wrap_code_block("fn main() {}", false);
    assert_eq!(result, "fn main() {}");
    assert!(!result.contains("```"));
}

#[test]
fn adds_line_numbers() {
    use code2prompt_core::path::wrap_code_block;
    let result = wrap_code_block("line one\nline two", true);
    assert!(result.contains("1 |"));
    assert!(result.contains("2 |"));
    assert!(!result.contains("```"));
}
