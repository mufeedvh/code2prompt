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
