//! Tool behavior over the wire: `tools/call` against the spawned server.

use rmcp::model::CallToolRequestParams;

use crate::common::{arguments, make_codebase, start_client};

fn text_of(result: &rmcp::model::CallToolResult) -> &str {
    result
        .content
        .first()
        .and_then(|block| block.as_text())
        .map(|text| text.text.as_str())
        .expect("expected a text content block")
}

#[tokio::test]
async fn code2prompt_returns_prompt_and_structured_metadata() -> anyhow::Result<()> {
    let dir = make_codebase();
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("code2prompt")
                .with_arguments(arguments(serde_json::json!({ "path": dir.path() }))),
        )
        .await?;

    assert_ne!(result.is_error, Some(true));
    let text = text_of(&result).to_string();
    assert!(text.contains("fn main()"), "prompt should embed main.rs");
    assert!(text.contains("main.rs"));

    let structured = result.structured_content.as_ref().expect("structured content");
    assert!(structured["token_count"].as_u64().unwrap() > 0);
    assert_eq!(structured["files"].as_array().unwrap().len(), 3);
    assert_eq!(
        structured["prompt"].as_str().unwrap().len(),
        text.len(),
        "structured prompt must match the text content"
    );
    assert!(!structured["model_info"].as_str().unwrap().is_empty());

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn code2prompt_honors_include_and_exclude() -> anyhow::Result<()> {
    let dir = make_codebase();
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("code2prompt").with_arguments(arguments(
                serde_json::json!({
                    "path": dir.path(),
                    "include": ["**/*.rs"],
                    "exclude": ["tests/**"],
                }),
            )),
        )
        .await?;

    assert_ne!(result.is_error, Some(true));
    let structured = result.structured_content.as_ref().expect("structured content");
    assert_eq!(
        structured["files"],
        serde_json::json!(["main.rs"]),
        "only main.rs should remain after include/exclude"
    );
    assert!(text_of(&result).contains("fn main()"));
    assert!(!text_of(&result).contains("#[test]"));

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn code2prompt_json_output_format_is_parseable() -> anyhow::Result<()> {
    let dir = make_codebase();
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("code2prompt").with_arguments(arguments(
                serde_json::json!({ "path": dir.path(), "output_format": "json" }),
            )),
        )
        .await?;

    assert_ne!(result.is_error, Some(true));
    let text = text_of(&result);
    let envelope: serde_json::Value = serde_json::from_str(text).expect("json output format");
    assert!(envelope["prompt"].as_str().unwrap().contains("fn main()"));
    assert!(envelope["token_count"].as_u64().unwrap() > 0);

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn code2prompt_with_missing_path_is_a_tool_error() -> anyhow::Result<()> {
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("code2prompt")
                .with_arguments(arguments(serde_json::json!({ "path": "/no/such/path" }))),
        )
        .await?;

    // Business errors are reported as tool errors (isError), not protocol errors.
    assert_eq!(result.is_error, Some(true));
    assert!(text_of(&result).contains("path does not exist"));

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn list_files_returns_inventory_without_full_prompt() -> anyhow::Result<()> {
    let dir = make_codebase();
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("list_files")
                .with_arguments(arguments(serde_json::json!({ "path": dir.path() }))),
        )
        .await?;

    assert_ne!(result.is_error, Some(true));
    let structured = result.structured_content.as_ref().expect("structured content");
    let mut files: Vec<_> = structured["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    files.sort_unstable();
    assert_eq!(files, vec!["README.md", "main.rs", "tests/test.rs"]);
    assert!(structured["source_tree"].as_str().unwrap().contains("main.rs"));
    // The file list must not embed file contents.
    assert!(!text_of(&result).contains("fn main()"));

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn list_files_honors_include() -> anyhow::Result<()> {
    let dir = make_codebase();
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("list_files").with_arguments(arguments(
                serde_json::json!({ "path": dir.path(), "include": ["**/*.md"] }),
            )),
        )
        .await?;

    assert_ne!(result.is_error, Some(true));
    let structured = result.structured_content.as_ref().expect("structured content");
    assert_eq!(structured["files"], serde_json::json!(["README.md"]));

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn list_files_with_missing_path_is_a_tool_error() -> anyhow::Result<()> {
    let client = start_client().await?;

    let result = client
        .call_tool(
            CallToolRequestParams::new("list_files")
                .with_arguments(arguments(serde_json::json!({ "path": "/no/such/path" }))),
        )
        .await?;

    assert_eq!(result.is_error, Some(true));
    assert!(text_of(&result).contains("path does not exist"));

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn single_file_path_is_supported() -> anyhow::Result<()> {
    let dir = make_codebase();
    let client = start_client().await?;
    let file = dir.path().join("main.rs");

    let result = client
        .call_tool(
            CallToolRequestParams::new("code2prompt")
                .with_arguments(arguments(serde_json::json!({ "path": file }))),
        )
        .await?;

    assert_ne!(result.is_error, Some(true));
    assert!(text_of(&result).contains("fn main()"));
    let structured = result.structured_content.as_ref().expect("structured content");
    // A single-file path is its own root, so the file list holds one entry.
    assert_eq!(structured["files"].as_array().unwrap().len(), 1);

    client.cancel().await?;
    Ok(())
}
