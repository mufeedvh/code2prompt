use super::fixtures::project;
use code2prompt_core::template::OutputFormat;
use code2prompt_core::{Code2PromptConfig, Code2PromptSession};
use rstest::rstest;
use std::fs;
use tempfile::TempDir;

#[test]
fn every_output_format_carries_the_compressed_text() {
    for format in [
        OutputFormat::Markdown,
        OutputFormat::Xml,
        OutputFormat::Json,
    ] {
        let dir = project();
        let config = Code2PromptConfig::builder()
            .path(dir.path().to_path_buf())
            .compress(true)
            .output_format(format)
            .build()
            .unwrap();
        let mut s = Code2PromptSession::new(config);
        let out = s.generate_prompt().unwrap();
        assert!(out.prompt.contains("def add(self, a, b):"), "{format:?}");
        assert!(
            !out.prompt.contains("return a + b"),
            "{format:?} leaked body"
        );
    }
}

#[test]
fn omits_unrequested_code_map() {
    let dir = project();
    let config = Code2PromptConfig::builder()
        .path(dir.path().to_path_buf())
        .compress(true)
        .build()
        .unwrap();
    let mut s = Code2PromptSession::new(config);
    let out = s.generate_prompt().unwrap();
    assert!(!out.prompt.contains("Code Map:"), "{}", out.prompt);
}

#[rstest]
#[case::markdown(OutputFormat::Markdown)]
#[case::xml(OutputFormat::Xml)]
#[case::json(OutputFormat::Json)]
fn combined_flags(#[case] format: OutputFormat) {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("lib.rs"),
        "struct A;\nimpl A { fn a() { secret(); } fn b() { secret(); } }",
    )
    .unwrap();
    let config = Code2PromptConfig::builder()
        .path(dir.path())
        .compress(true)
        .entity_map(true)
        .line_numbers(true)
        .output_format(format)
        .build()
        .unwrap();
    let mut s = Code2PromptSession::new(config);
    let output = s.generate_prompt().unwrap();
    assert!(!output.prompt.contains("secret"), "{}", output.prompt);
    for name in ["a", "b"] {
        assert!(
            output
                .prompt
                .contains(&format!("   2 |     fn {name}() {{")),
            "{}",
            output.prompt
        );
        let file = &s.data.files.as_ref().unwrap()[0];
        let entity = file.entities.iter().find(|e| e.name == name).unwrap();
        assert_eq!(entity.parent.as_deref(), Some("A"));
        assert!(
            entity
                .signature
                .as_ref()
                .unwrap()
                .contains(&format!("fn {name}()"))
        );
    }
    match format {
        OutputFormat::Markdown => assert!(output.prompt.contains("Code Map:")),
        OutputFormat::Xml => {
            assert!(output.prompt.contains("<code-map>"));
            assert!(output.prompt.contains("<files>"));
        }
        OutputFormat::Json => {
            let json: serde_json::Value = serde_json::from_str(&output.prompt).unwrap();
            assert_eq!(json["token_count"], output.token_count);
            assert!(json["code_map"][0]["entities"].is_array());
            assert!(json["prompt"].as_str().unwrap().contains("<code-map>"));
        }
    }
}

#[test]
fn file_as_root_is_compressed() {
    let dir = project();
    let config = Code2PromptConfig::builder()
        .path(dir.path().join("app.ts"))
        .compress(true)
        .entity_map(true)
        .build()
        .unwrap();
    let mut s = Code2PromptSession::new(config);
    let out = s.generate_prompt().unwrap();
    assert!(!out.prompt.contains("console.log"), "{}", out.prompt);
    assert!(
        out.prompt.contains("`app.ts`:\n  - class Service"),
        "{}",
        out.prompt
    );
    assert_eq!(out.files, ["app.ts"]);
}
