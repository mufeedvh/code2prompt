use code2prompt_core::file_processor::*;
use std::path::PathBuf;

#[test]
fn with_headers_and_data() {
    let processor = CsvProcessor;
    let content = b"name,age,city\nAlice,30,NYC\nBob,25,LA\nCharlie,35,SF";
    let result = processor
        .process(content, &PathBuf::from("test.csv"))
        .unwrap();

    assert!(result.contains("Headers: name, age, city"));
    assert!(result.contains("Sample: \"Alice\", \"30\", \"NYC\""));
    assert!(result.contains("[2 more rows omitted]"));
}

#[test]
fn with_quoted_fields() {
    let processor = CsvProcessor;
    let content =
        b"name,description\n\"John Doe\",\"Software Engineer, Senior\"\n\"Jane\",\"Manager\"";
    let result = processor
        .process(content, &PathBuf::from("test.csv"))
        .unwrap();

    assert!(result.contains("Headers: name, description"));
    assert!(result.contains("Sample: \"John Doe\", \"Software Engineer, Senior\""));
}

#[test]
fn empty() {
    let processor = CsvProcessor;
    let content = b"name,age\n";
    let result = processor
        .process(content, &PathBuf::from("test.csv"))
        .unwrap();

    assert!(result.contains("Headers: name, age"));
    assert!(result.contains("(No data rows found)"));
}

#[test]
fn malformed_fallback() {
    let processor = CsvProcessor;
    let content = b"not a valid csv file\nwith random\ncontent";
    let result = processor
        .process(content, &PathBuf::from("test.csv"))
        .unwrap();

    // Should fallback to raw text
    assert!(result.contains("not a valid csv file"));
}

#[test]
fn non_utf8_content() {
    // "Zürich" and "Köln" in Windows-1252, the encoding Excel uses for "CSV" in Western Europe
    let content = b"name,city\nAlice,Z\xFCrich\nBob,K\xF6ln\nCarol,Paris\n";
    let result = CsvProcessor
        .process(content, &PathBuf::from("test.csv"))
        .unwrap();

    assert!(result.contains("Headers: name, city"), "got: {result}");
    assert!(result.contains("Sample: \"Alice\", \"Zürich\""));
    assert!(result.contains("[2 more rows omitted]"));
}
