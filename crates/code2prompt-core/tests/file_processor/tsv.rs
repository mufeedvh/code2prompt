use code2prompt_core::file_processor::*;
use std::path::PathBuf;

#[test]
fn with_headers_and_data() {
    let processor = TsvProcessor;
    let content = b"name\tage\tcity\nAlice\t30\tNYC\nBob\t25\tLA\nCharlie\t35\tSF";
    let result = processor
        .process(content, &PathBuf::from("test.tsv"))
        .unwrap();

    assert!(result.contains("TSV Schema"));
    assert!(result.contains("Headers: name, age, city"));
    assert!(result.contains("Sample: \"Alice\", \"30\", \"NYC\""));
    assert!(result.contains("[2 more rows omitted]"));
}

#[test]
fn with_spaces() {
    let processor = TsvProcessor;
    let content = b"name\tdescription\nJohn Doe\tSoftware Engineer\nJane\tManager";
    let result = processor
        .process(content, &PathBuf::from("test.tsv"))
        .unwrap();

    assert!(result.contains("TSV Schema"));
    assert!(result.contains("Headers: name, description"));
    assert!(result.contains("Sample: \"John Doe\", \"Software Engineer\""));
}

#[test]
fn empty() {
    let processor = TsvProcessor;
    let content = b"name\tage\n";
    let result = processor
        .process(content, &PathBuf::from("test.tsv"))
        .unwrap();

    assert!(result.contains("Headers: name, age"));
    assert!(result.contains("(No data rows found)"));
}

#[test]
fn non_utf8_content() {
    let content = b"name\tcity\nAlice\tZ\xFCrich\nBob\tK\xF6ln\nCarol\tParis\n";
    let result = TsvProcessor
        .process(content, &PathBuf::from("test.tsv"))
        .unwrap();

    assert!(result.contains("TSV Schema"), "got: {result}");
    assert!(result.contains("Sample: \"Alice\", \"Zürich\""));
    assert!(result.contains("[2 more rows omitted]"));
}
