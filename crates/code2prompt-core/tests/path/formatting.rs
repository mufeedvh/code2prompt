use super::fixtures::{find_file, simple_dir_structure};
use code2prompt_core::configuration::Code2PromptConfig;
use code2prompt_core::path::{traverse_directory, wrap_code_block};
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

    let file = find_file(&files, "file1.txt").expect("missing file1.txt");
    assert!(file.code.contains("1 | Content 1"));
}

#[test]
fn omits_backtick_fences() {
    let result = wrap_code_block("fn main() {}", false);
    assert_eq!(result, "fn main() {}");
    assert!(!result.contains("```"));
}

#[test]
fn adds_line_numbers() {
    let result = wrap_code_block("line one\nline two", true);
    assert!(result.contains("1 |"));
    assert!(result.contains("2 |"));
    assert!(!result.contains("```"));
}
