//! Protocol-level behavior over stdio: handshake metadata and tool discovery.

use rmcp::model::ErrorCode;

use crate::common::{arguments, start_client};

#[tokio::test]
async fn handshake_advertises_code2prompt_server_info() -> anyhow::Result<()> {
    let client = start_client().await?;
    let info = client.peer_info().expect("peer info after handshake");
    let server_info = info.server_info.as_ref().expect("server info");
    assert_eq!(server_info.name, "code2prompt-mcp");
    assert_eq!(server_info.version, env!("CARGO_PKG_VERSION"));
    assert!(info.capabilities.tools.is_some());
    assert!(info.instructions.is_some());
    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn tools_list_contains_code2prompt_and_list_files() -> anyhow::Result<()> {
    let client = start_client().await?;
    let result = client.list_tools(None).await?;
    let mut names: Vec<_> = result.tools.iter().map(|t| t.name.as_ref()).collect();
    names.sort_unstable();
    assert_eq!(names, vec!["code2prompt", "list_files"]);

    let code2prompt = result
        .tools
        .iter()
        .find(|t| t.name.as_ref() == "code2prompt")
        .expect("code2prompt tool");
    assert!(code2prompt.description.is_some());
    let schema = &code2prompt.input_schema;
    assert_eq!(schema["type"], "object");
    let required = schema["required"]
        .as_array()
        .expect("required array")
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(required, vec!["path"]);
    for property in [
        "path",
        "include",
        "exclude",
        "output_format",
        "line_numbers",
        "sort",
        "encoding",
        "template",
        "diff",
    ] {
        assert!(
            schema["properties"].get(property).is_some(),
            "missing property {property} in code2prompt input schema"
        );
    }
    // Enum fields must expose their allowed values (schemars puts named types
    // in `$defs`, with `anyOf: [$ref, null]` for optional fields).
    let formats = schema["$defs"]["OutputFormatArg"]["enum"]
        .as_array()
        .expect("output_format enum");
    assert_eq!(
        formats
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["markdown", "xml", "json"]
    );
    let sorts = schema["$defs"]["SortArg"]["enum"]
        .as_array()
        .expect("sort enum");
    assert_eq!(
        sorts
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["name_asc", "name_desc", "date_asc", "date_desc"]
    );

    let list_files = result
        .tools
        .iter()
        .find(|t| t.name.as_ref() == "list_files")
        .expect("list_files tool");
    assert!(list_files.input_schema["properties"].get("include").is_some());

    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn unknown_tool_is_a_protocol_error() -> anyhow::Result<()> {
    let client = start_client().await?;
    let err = client
        .call_tool(rmcp::model::CallToolRequestParams::new("no_such_tool"))
        .await
        .expect_err("unknown tool must fail");
    let rmcp::ServiceError::McpError(error) = err else {
        panic!("expected McpError, got {err:?}");
    };
    // rmcp reports an unknown tool name as invalid params.
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert!(!error.message.is_empty());
    client.cancel().await?;
    Ok(())
}

#[tokio::test]
async fn invalid_arguments_are_reported_as_tool_errors() -> anyhow::Result<()> {
    let client = start_client().await?;
    let dir = crate::common::make_codebase();

    // `path` is required by the input schema; rmcp surfaces argument
    // deserialization failures as tool errors (isError), not protocol errors.
    let cases = [
        (
            serde_json::json!({ "include": ["**/*.rs"] }),
            "missing field `path`",
        ),
        (
            serde_json::json!({ "path": dir.path(), "line_numbers": "yes" }),
            "failed to deserialize parameters",
        ),
        (
            serde_json::json!({ "path": dir.path(), "output_format": "yaml" }),
            "failed to deserialize parameters",
        ),
    ];
    for (args, expected_message) in cases {
        let result = client
            .call_tool(
                rmcp::model::CallToolRequestParams::new("code2prompt")
                    .with_arguments(arguments(args)),
            )
            .await?;
        assert_eq!(result.is_error, Some(true), "arguments must be rejected");
        let text = result
            .content
            .first()
            .and_then(|block| block.as_text())
            .expect("text content")
            .text
            .clone();
        assert!(
            text.contains(expected_message),
            "expected {expected_message:?} in {text:?}"
        );
    }

    client.cancel().await?;
    Ok(())
}
