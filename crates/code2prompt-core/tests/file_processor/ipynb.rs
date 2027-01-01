use code2prompt_core::file_processor::*;
use rstest::rstest;
use std::path::PathBuf;

#[test]
fn with_code_cells() {
    let processor = JupyterNotebookProcessor::default();
    let content = r##"{
            "cells": [
                {
                    "cell_type": "code",
                    "source": ["import pandas as pd\n", "df = pd.read_csv(\"data.csv\")"]
                },
                {
                    "cell_type": "markdown",
                    "source": ["# This is a title"]
                },
                {
                    "cell_type": "code",
                    "source": "df.head()"
                }
            ]
        }"##;

    let result = processor
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(result.contains("Jupyter Notebook Summary"));
    assert!(result.contains("Total cells: 3 (2 code, 1 markdown, 0 raw)"));
    assert!(result.contains("Code Cell #1:"));
    assert!(result.contains("import pandas as pd"));
    assert!(result.contains("Code Cell #2:"));
    assert!(result.contains("df.head()"));
    assert!(!result.contains("Markdown Cell"));
}

#[test]
fn with_many_code_cells() {
    let processor = JupyterNotebookProcessor::default();
    let content = r#"{
            "cells": [
                {"cell_type": "code", "source": "cell1"},
                {"cell_type": "code", "source": "cell2"},
                {"cell_type": "code", "source": "cell3"},
                {"cell_type": "code", "source": "cell4"},
                {"cell_type": "code", "source": "cell5"}
            ]
        }"#;

    let result = processor
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(result.contains("Total cells: 5 (5 code, 0 markdown, 0 raw)"));
    assert!(result.contains("Code Cell #1:"));
    assert!(result.contains("Code Cell #2:"));
    assert!(result.contains("Code Cell #3:"));
    assert!(result.contains("[2 more code cells omitted]"));
    assert!(!result.contains("Code Cell #4:"));
}

#[test]
fn custom_max_code_cells() {
    let processor = JupyterNotebookProcessor::new(IpynbProcessorConfig {
        max_code_cells: 5,
        ..IpynbProcessorConfig::default()
    });
    let content = r#"{
            "cells": [
                {"cell_type": "code", "source": "cell1"},
                {"cell_type": "code", "source": "cell2"},
                {"cell_type": "code", "source": "cell3"},
                {"cell_type": "code", "source": "cell4"},
                {"cell_type": "code", "source": "cell5"}
            ]
        }"#;

    let result = processor
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(result.contains("Code Cell #5:"));
    assert!(!result.contains("omitted"));
}

#[test]
fn include_outputs() {
    let processor = JupyterNotebookProcessor::new(IpynbProcessorConfig {
        include_outputs: true,
        ..IpynbProcessorConfig::default()
    });
    let content = r#"{
            "cells": [
                {
                    "cell_type": "code",
                    "source": "print('hi')",
                    "outputs": [
                        {"output_type": "stream", "name": "stdout", "text": ["hi\n"]}
                    ]
                }
            ]
        }"#;

    let result = processor
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(result.contains("Output:"));
    assert!(result.contains("hi"));
}

#[test]
fn include_markdown() {
    let processor = JupyterNotebookProcessor::new(IpynbProcessorConfig {
        include_markdown: true,
        ..IpynbProcessorConfig::default()
    });
    let content = r##"{
            "cells": [
                {"cell_type": "markdown", "source": "# Title"},
                {"cell_type": "code", "source": "x = 1"}
            ]
        }"##;

    let result = processor
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(result.contains("Markdown Cell #1:"));
    assert!(result.contains("# Title"));
    assert!(result.contains("Code Cell #1:"));
}

#[test]
fn no_code_cells() {
    let processor = JupyterNotebookProcessor::default();
    let content = r##"{
            "cells": [
                {"cell_type": "markdown", "source": "# Title"},
                {"cell_type": "markdown", "source": "Some text"}
            ]
        }"##;

    let result = processor
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(result.contains("Total cells: 2 (0 code, 2 markdown, 0 raw)"));
    assert!(result.contains("(No code cells found)"));
}

#[test]
fn invalid_json() {
    let processor = JupyterNotebookProcessor::default();
    let content = b"not a valid json";

    let result = processor.process(content, &PathBuf::from("test.ipynb"));
    assert!(result.is_err());
}

#[test]
fn with_fallback() {
    let processor = JupyterNotebookProcessor::default();
    let content = b"invalid notebook content";

    let result = processor
        .process_with_fallback(content, &PathBuf::from("test.ipynb"))
        .unwrap();

    // Should fallback to raw text
    assert!(result.contains("invalid notebook content"));
}

#[rstest]
#[case::language_info(r#"{"language_info": {"name": "R"}}"#, "r")]
#[case::kernelspec(
    r#"{"kernelspec": {"name": "julia-1.11", "language": "julia"}}"#,
    "julia"
)]
#[case::language_info_wins(
    r#"{"kernelspec": {"language": "python"}, "language_info": {"name": "scala"}}"#,
    "scala"
)]
#[case::no_language("{}", "python")]
fn code_fence_uses_notebook_language(#[case] metadata: &str, #[case] language: &str) {
    let content =
        format!(r#"{{"cells": [{{"cell_type": "code", "source": "x"}}], "metadata": {metadata}}}"#);

    let result = JupyterNotebookProcessor::default()
        .process(content.as_bytes(), &PathBuf::from("test.ipynb"))
        .unwrap();

    assert!(
        result.contains(&format!("```{language}\nx\n```")),
        "{result}"
    );
}

#[rstest]
#[case("print('hello')", "```")]
#[case("text = '''\n```\nexample\n```\n'''", "````")]
#[case("text = '''\n````\nexample\n````\n'''", "`````")]
fn code_fences_enclose_backticks(#[case] source: &str, #[case] fence: &str) {
    let notebook = serde_json::json!({
        "cells": [{"cell_type": "code", "source": source}]
    });
    let result = JupyterNotebookProcessor::default()
        .process(
            notebook.to_string().as_bytes(),
            &PathBuf::from("example.ipynb"),
        )
        .unwrap();
    assert!(
        result.contains(&format!("{fence}python\n{source}\n{fence}\n")),
        "{result}"
    );
}
