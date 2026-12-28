use code2prompt_core::file_processor::*;
use std::path::PathBuf;

#[test]
fn with_multiple_lines() {
    let processor = JsonLinesProcessor;
    let content = b"{\"id\":1,\"name\":\"Alice\",\"age\":30}\n{\"id\":2,\"name\":\"Bob\",\"age\":25}\n{\"id\":3,\"name\":\"Charlie\",\"age\":35}";
    let result = processor
        .process(content, &PathBuf::from("test.jsonl"))
        .unwrap();

    assert!(result.contains("JSONL Schema"));
    assert!(
        result.contains("Fields: id, name, age")
            || result.contains("Fields: name, id, age")
            || result.contains("Fields: age, id, name")
    );
    assert!(result.contains("Sample: {\"id\":1,\"name\":\"Alice\",\"age\":30}"));
    assert!(result.contains("[2 more lines omitted]"));
}

#[test]
fn single_line() {
    let processor = JsonLinesProcessor;
    let content = b"{\"user\":\"john\",\"action\":\"login\"}";
    let result = processor
        .process(content, &PathBuf::from("test.jsonl"))
        .unwrap();

    assert!(result.contains("JSONL Schema"));
    assert!(result.contains("user") && result.contains("action"));
    assert!(result.contains("Sample: {\"user\":\"john\",\"action\":\"login\"}"));
    assert!(!result.contains("more lines omitted"));
}

#[test]
fn with_nested_objects() {
    let processor = JsonLinesProcessor;
    let content = b"{\"id\":1,\"user\":{\"name\":\"Alice\",\"email\":\"alice@example.com\"}}\n{\"id\":2,\"user\":{\"name\":\"Bob\",\"email\":\"bob@example.com\"}}";
    let result = processor
        .process(content, &PathBuf::from("test.jsonl"))
        .unwrap();

    assert!(result.contains("JSONL Schema"));
    assert!(result.contains("id") && result.contains("user"));
}

#[test]
fn empty_file() {
    let processor = JsonLinesProcessor;
    let content = b"";
    let result = processor.process(content, &PathBuf::from("test.jsonl"));

    assert!(result.is_err());
}

#[test]
fn invalid_json() {
    let processor = JsonLinesProcessor;
    let content = b"not a valid json\nanother line";
    let result = processor.process(content, &PathBuf::from("test.jsonl"));

    assert!(result.is_err());
}

#[test]
fn with_fallback() {
    let processor = JsonLinesProcessor;
    let content = b"invalid json content";
    let result = processor
        .process_with_fallback(content, &PathBuf::from("test.jsonl"))
        .unwrap();

    // Should fallback to raw text
    assert!(result.contains("invalid json content"));
}

#[test]
fn non_utf8_gb2312_content() {
    let processor = JsonLinesProcessor;
    let mut line = Vec::new();
    // Build a JSON object with a GB2312 value ("你好" = 0xC4E3 0xBAC3) repeated
    // so chardetng has enough context to detect the legacy encoding reliably.
    line.extend_from_slice(b"{\"msg\":\"");
    for _ in 0..25 {
        line.extend_from_slice(&[0xC4, 0xE3, 0xBA, 0xC3]);
    }
    line.extend_from_slice(b"\",\"id\":1}\n{\"msg\":\"second\",\"id\":2}");

    let result = processor
        .process(&line, &PathBuf::from("test.jsonl"))
        .unwrap();

    assert!(
        result.contains("你好你好"),
        "Expected decoded GB2312 text in: {result}"
    );
    assert!(result.contains("Sample: {\"msg\":\""));
    assert!(result.contains("[1 more lines omitted]"));

    // The full directory traversal path drops files whose processed output still
    // contains U+FFFD when the raw bytes are not valid UTF-8.
    let temp_dir = tempfile::TempDir::new().unwrap();
    std::fs::write(temp_dir.path().join("data.jsonl"), &line).unwrap();
    let config = code2prompt_core::configuration::Code2PromptConfig::builder()
        .path(temp_dir.path().to_path_buf())
        .build()
        .unwrap();
    let (_, files) = code2prompt_core::path::traverse_directory(&config, None).unwrap();
    assert_eq!(files.len(), 1, "non-UTF-8 JSONL file should not be dropped");
    assert!(files[0].code.contains("你好你好"));
}

#[test]
fn utf8_with_bom() {
    let content = "\u{feff}{\"msg\":\"café\"}";
    let result = JsonLinesProcessor
        .process(content.as_bytes(), &PathBuf::from("test.jsonl"))
        .unwrap();

    assert!(result.contains("Sample: {\"msg\":\"café\"}"));
}
