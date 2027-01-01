use code2prompt_core::template::{
    extract_root_variables, extract_undefined_variables, handlebars_setup, render_template,
};

use serde_json::json;

mod handlebars {
    use super::*;

    #[test]
    fn setup() {
        let template_str = "Hello, {{name}}!";
        let template_name = "test_template";

        // Call the handlebars_setup function
        let handlebars =
            handlebars_setup(template_str, template_name).expect("Failed to set up Handlebars");

        // Prepare the data
        let data = json!({
            "name": "Bernard"
        });

        // Render the template
        let rendered = render_template(&handlebars, "test_template", &data);

        // Assert the result
        match rendered {
            Ok(output) => assert_eq!(output, "Hello, Bernard!"),
            Err(e) => panic!("Template rendering failed: {}", e),
        }
    }

    #[test]
    fn extracts_undefined_variables() {
        let template_str = "{{name}} is learning {{language}} and {{framework}}!";
        let variables = extract_undefined_variables(template_str);
        assert_eq!(variables, vec!["name", "language", "framework"]);
    }

    #[test]
    fn ignores_handlebars_keywords() {
        let template_str =
            "{{#if git_diff}}{{ name }}{{else}}none{{/if}}{{#each files}}{{this}}{{/each}}";
        let variables = extract_undefined_variables(template_str);
        assert_eq!(variables, vec!["name"]);
    }

    #[test]
    fn ignores_item_fields_inside_context_blocks() {
        let template_str = "{{#each files}}{{path}} {{token_count}}\
            {{#if code}}{{extension}} {{mod_time}}{{/if}}{{else}}{{empty_note}}{{/each}}\
            {{#with metadata}}{{is_dir}}{{/with}}\
            {{#if git_diff}}{{heading}}{{/if}}{{{footer}}}";
        let variables = extract_undefined_variables(template_str);
        assert_eq!(variables, vec!["empty_note", "heading", "footer"]);
    }

    #[test]
    fn root_references_preserve_order_and_repetitions() {
        let source = "{{z}}{{source_tree}}{{~ a ~}}{{no_codeblock}}{{z}}{{this}}";
        assert_eq!(
            extract_root_variables(source).unwrap(),
            ["z", "source_tree", "a", "no_codeblock", "z"]
        );
        assert_eq!(extract_undefined_variables(source), ["z", "a", "z"]);
    }

    #[test]
    fn conditionals_and_inverse_branches_keep_their_surrounding_context() {
        let source = "{{#if files}}{{#unless git_diff}}{{title}}{{else}}{{diff_title}}{{/unless}}\
            {{#with metadata}}{{#unless hidden}}{{field}}{{/unless}}\
            {{else}}{{fallback}}{{/with}}{{/if}}\
            {{#each files}}{{#with metadata}}{{field}}{{else}}{{item_note}}{{/with}}{{/each}}";
        assert_eq!(
            extract_undefined_variables(source),
            ["title", "diff_title", "fallback"]
        );
    }

    #[test]
    fn ignores_escaped_and_commented_expressions() {
        let source = r"\{{escaped}} {{! comment }} {{!-- {{hidden}} --}} {{visible}}";
        assert_eq!(extract_undefined_variables(source), ["visible"]);
    }

    #[test]
    fn invalid_templates_return_no_partial_prompts() {
        let source = "{{name}}{{#if files}}";
        assert!(extract_root_variables(source).is_err());
        assert!(extract_undefined_variables(source).is_empty());
    }

    #[rstest::rstest]
    #[case::markdown(include_str!("../src/default_template_md.hbs"))]
    #[case::xml(include_str!("../src/default_template_xml.hbs"))]
    fn default_templates_need_no_user_variables(#[case] template_str: &str) {
        handlebars_setup(template_str, "default").unwrap();
        assert!(extract_undefined_variables(template_str).is_empty());
    }
}

mod rendering {
    use super::*;

    #[test]
    fn substitutes_variables() {
        let template_str = "{{greeting}}, {{name}}!";
        let template_name = "test_template";
        let handlebars = handlebars_setup(template_str, template_name).unwrap();
        let data = json!({ "greeting": "Hello", "name": "Bernard" });
        let rendered = render_template(&handlebars, template_name, &data);

        match rendered {
            Ok(output) => assert_eq!(output, "Hello, Bernard!"),
            Err(e) => panic!("Template rendering failed: {}", e),
        }
    }

    #[test]
    fn normalizes_crlf_template_line_endings() {
        let template_str = "line1\r\nline2\r\n";
        let handlebars = handlebars_setup(template_str, "crlf").unwrap();
        let rendered = render_template(&handlebars, "crlf", &json!({})).unwrap();

        assert_eq!(rendered, "line1\nline2");
    }
}

mod xml {
    #[test]
    fn omits_markdown_fences_and_preserves_indentation() {
        use code2prompt_core::template::{handlebars_setup, render_template};
        let template_str = include_str!("../src/default_template_xml.hbs");
        let handlebars = handlebars_setup(template_str, "xml").unwrap();
        let data = serde_json::json!({
            "absolute_code_path": "/some/path",
            "source_tree": "src/\n  main.rs",
            "files": [{
                "path": "main.rs",
                "extension": "rs",
                "code": "fn main() {\n    println!(\"hello\");\n}"
            }],
            "no_codeblock": false
        });
        let rendered = render_template(&handlebars, "xml", &data).unwrap();

        assert_eq!(
            rendered,
            r#"<directory>/some/path</directory>

<source-tree>
src/
  main.rs
</source-tree>

<files>
  <file path="main.rs">
fn main() {
    println!("hello");
}
  </file>
</files>"#
        );
        assert!(!rendered.contains("```"));
    }

    #[test]
    fn lists_code_map_before_files() {
        use code2prompt_core::template::{handlebars_setup, render_template};
        let template_str = include_str!("../src/default_template_xml.hbs");
        let handlebars = handlebars_setup(template_str, "xml").unwrap();
        let data = serde_json::json!({
            "absolute_code_path": "/some/path",
            "source_tree": "main.rs",
            "code_map": [{
                "path": "main.rs",
                "entities": [
                    {"kind": "struct", "name": "App", "start_line": 1, "end_line": 1},
                    {
                        "kind": "function",
                        "name": "main",
                        "signature": "fn main()",
                        "start_line": 3,
                        "end_line": 5
                    }
                ]
            }],
            "files": []
        });
        let rendered = render_template(&handlebars, "xml", &data).unwrap();

        assert_eq!(
            rendered,
            r#"<directory>/some/path</directory>

<source-tree>
main.rs
</source-tree>

<code-map>
  <file path="main.rs">
    struct App (lines 1-1)
    function main `fn main()` (lines 3-5)
  </file>
</code-map>

<files>
</files>"#
        );
    }

    #[test]
    fn ignores_markdown_codeblock_setting() {
        use code2prompt_core::template::{handlebars_setup, render_template};
        let template_str = include_str!("../src/default_template_xml.hbs");
        let handlebars = handlebars_setup(template_str, "xml").unwrap();
        let mut data = serde_json::json!({
            "absolute_code_path": "/some/path",
            "source_tree": "tree",
            "files": [{"path": "main.rs", "extension": "rs", "code": "fn main() {}"}],
            "no_codeblock": false
        });
        let with_codeblocks_enabled = render_template(&handlebars, "xml", &data).unwrap();

        data["no_codeblock"] = serde_json::Value::Bool(true);
        let with_codeblocks_disabled = render_template(&handlebars, "xml", &data).unwrap();

        assert_eq!(with_codeblocks_enabled, with_codeblocks_disabled);
        assert!(!with_codeblocks_enabled.contains("```"));
    }
}

mod code_fence {
    use code2prompt_core::template::{handlebars_setup, render_template};
    use rstest::rstest;
    use serde_json::json;

    #[rstest]
    #[case::no_backticks("let a = 1;", "```")]
    #[case::inline_code("use `ls` or ``x``", "```")]
    #[case::nested_block("text\n```sh\nls\n```", "````")]
    #[case::longer_block("`````\n```\n`````", "``````")]
    fn default_markdown_fence_outlasts_content(#[case] code: &str, #[case] fence: &str) {
        let template = include_str!("../src/default_template_md.hbs");
        let handlebars = handlebars_setup(template, "markdown").unwrap();
        let data = json!({
            "files": [{ "path": "a.md", "extension": "md", "code": code }],
            "no_codeblock": false
        });
        let rendered = render_template(&handlebars, "markdown", &data).unwrap();

        assert!(rendered.ends_with(&format!("`a.md`:\n\n{fence}md\n{code}\n{fence}")));
    }
}

mod git_templates {
    use code2prompt_core::template::{handlebars_setup, render_template};
    use rstest::rstest;
    use serde_json::json;

    #[rstest]
    #[case::commit(include_str!("../templates/write-git-commit.hbs"), "git_diff")]
    #[case::pull_request_diff(include_str!("../templates/write-github-pull-request.hbs"), "git_diff_branch")]
    #[case::pull_request_log(include_str!("../templates/write-github-pull-request.hbs"), "git_log_branch")]
    fn fence_outlasts_git_output(#[case] template: &str, #[case] variable: &str) {
        let handlebars = handlebars_setup(template, "git").unwrap();
        let data = json!({ variable: " ```\n+code" });
        let rendered = render_template(&handlebars, "git", &data).unwrap();

        assert!(rendered.contains("````\n ```\n+code\n````"));
    }
}

mod write_to_file {
    use code2prompt_core::template::write_to_file;

    #[test]
    fn creates_missing_parent_directories() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let output = temp_dir
            .path()
            .join("nested")
            .join("output")
            .join("report.md");
        let output_str = output.to_str().unwrap();

        write_to_file(output_str, "# Report").unwrap();

        assert_eq!(std::fs::read_to_string(&output).unwrap(), "# Report");
    }

    #[test]
    fn overwrites_existing_file_in_existing_directory() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let output = temp_dir.path().join("report.md");
        let output_str = output.to_str().unwrap();

        write_to_file(output_str, "original content").unwrap();
        write_to_file(output_str, "new").unwrap();

        assert_eq!(std::fs::read_to_string(&output).unwrap(), "new");
    }
}
