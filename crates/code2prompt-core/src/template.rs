//! Template system for customizable prompt generation.
//!
//! This module provides the core template rendering functionality using the Handlebars templating engine.
//! It supports dynamic content generation with built-in variables for code content, file metadata, and
//! project structure. The system includes utilities for template validation, variable extraction, and
//! output management.
//!
//! ## Available Template Variables
//!
//! Templates can use the following built-in variables:
//! - `absolute_code_path` - Absolute path to the code directory
//! - `source_tree` - Directory structure visualization
//! - `files` - Collection of processed files with metadata
//! - `path` - Relative file paths
//! - `code` - File contents
//! - `extension` - File extension
//! - `no_codeblock` - Flag to control code block formatting
//! - `{{code_fence code}}` - Helper: a backtick fence long enough to wrap the text
//! - `git_diff` - Git diff content
//! - `git_diff_branch` - Git diff against specific branch
//! - `git_log_branch` - Git log for specific branch
//!
//! ## Usage Example
//!
//! ```rust
//! use code2prompt_core::template::{handlebars_setup, render_template};
//! use serde_json::json;
//!
//! let template = "# Code Analysis\n{{#each files}}\n## {{path}}\n```{{extension}}\n{{code}}\n```\n{{/each}}";
//! let handlebars = handlebars_setup(template, "analysis")?;
//! let data = json!({"files": [{"path": "main.rs", "extension": "rust", "code": "fn main() {}"}]});
//! let output = render_template(&handlebars, "analysis", &data)?;
//! # Ok::<(), anyhow::Error>(())
//! ```
use anyhow::{Result, anyhow};
use handlebars::{Handlebars, Template, handlebars_helper, no_escape, template::TemplateElement};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::io::Write;

// CommonMark 4.5: a fence is closed only by a run of backticks at least as long
// as its own, so it has to be longer than any run inside the block.
handlebars_helper!(code_fence: |content: str| {
    let longest = content.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat(3.max(longest + 1))
});

/// Creates and configures a Handlebars template engine instance.
///
/// Sets up a Handlebars instance with HTML escaping disabled (using `no_escape`)
/// and registers the provided template string under the specified name. This is
/// the primary setup function for template rendering in the code2prompt system.
///
/// CRLF and bare CR line endings in the template are normalized to LF (including
/// in custom templates); `{{code}}` file contents are not modified.
///
/// # Arguments
///
/// * `template_str` - The Handlebars template string containing template syntax
/// * `template_name` - Unique identifier for the template within the Handlebars registry
///
/// # Returns
///
/// * `Result<Handlebars<'static>>` - Configured Handlebars instance ready for rendering
///
/// # Errors
///
/// Returns an error if the template string contains invalid Handlebars syntax
/// or if template registration fails.
///
/// # Examples
///
/// ```rust
/// use code2prompt_core::template::handlebars_setup;
///
/// let template = "Hello {{name}}!";
/// let handlebars = handlebars_setup(template, "greeting")?;
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn handlebars_setup(template_str: &str, template_name: &str) -> Result<Handlebars<'static>> {
    let mut handlebars = Handlebars::new();
    handlebars.register_escape_fn(no_escape);
    handlebars.register_helper("code_fence", Box::new(code_fence));

    // Normalize template line endings so rendered output is identical across
    // platforms, even when templates are checked out with CRLF on Windows.
    let template_str = if template_str.contains('\r') {
        Cow::Owned(template_str.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(template_str)
    };

    handlebars
        .register_template_string(template_name, template_str.as_ref())
        .map_err(|e| anyhow!("Failed to register template: {}", e))?;

    Ok(handlebars)
}

/// Built-in template names and their descriptions.
pub const BUILTIN_VARIABLES: &[(&str, &str)] = &[
    ("absolute_code_path", "Path to the codebase directory"),
    ("source_tree", "Directory tree structure"),
    ("files", "Array of file objects with content"),
    ("git_diff", "Git diff output (if enabled)"),
    ("git_diff_branch", "Git diff between branches"),
    ("git_log_branch", "Git log between branches"),
    ("no_codeblock", "Disable Markdown code fences"),
    ("path", "File path (available in {{#each files}} context)"),
    (
        "code",
        "File content (available in {{#each files}} context)",
    ),
    (
        "extension",
        "File extension (available in {{#each files}} context)",
    ),
];

/// Identifies unrecognized template variables that may require user definition.
///
/// Scans a Handlebars template string and extracts variable names that are not part
/// of the built-in variable set. This is useful for template validation and helping
/// users identify custom variables they need to provide data for.
///
/// The function recognizes these built-in variables and excludes them from the result:
/// - `absolute_code_path`, `source_tree`, `files`, `path`, `code`, `extension`
/// - `no_codeblock`, `git_diff`, `git_diff_branch`, `git_log_branch`
///
/// The Handlebars keyword `this` is skipped as well.
///
/// Names inside `{{#each}}` and `{{#with}}` blocks are fields of the current item,
/// such as `token_count` inside `{{#each files}}`, so they are not reported. A
/// template that does not parse yields no variables.
///
/// # Arguments
///
/// * `template` - The Handlebars template string to analyze
///
/// # Returns
///
/// * `Vec<String>` - Collection of undefined variable names found in the template
///
/// # Examples
///
/// ```rust
/// use code2prompt_core::template::extract_undefined_variables;
///
/// let template = "{{code}} and {{custom_var}} with {{another_custom}}";
/// let undefined = extract_undefined_variables(template);
/// assert_eq!(undefined, vec!["custom_var", "another_custom"]);
/// ```
pub fn extract_undefined_variables(template: &str) -> Vec<String> {
    let mut variables = extract_root_variables(template).unwrap_or_default();
    variables.retain(|var| !BUILTIN_VARIABLES.iter().any(|(name, _)| var == name));
    variables
}

/// Returns bare root references, including built-ins, in source order with repetitions.
///
/// # Errors
///
/// Returns the Handlebars syntax error if the template cannot be compiled.
pub fn extract_root_variables(template: &str) -> Result<Vec<String>, handlebars::TemplateError> {
    let template = Template::compile(template)?;
    let mut variables = Vec::new();
    collect_root_variables(&template, &mut variables);
    Ok(variables)
}

/// Collects the plain identifiers that are looked up in the root context.
fn collect_root_variables(template: &Template, variables: &mut Vec<String>) {
    for element in &template.elements {
        match element {
            TemplateElement::Expression(tag) | TemplateElement::HtmlExpression(tag)
                if tag.params.is_empty() && tag.hash.is_empty() =>
            {
                if let Some(name) = tag.name.as_name()
                    && name != "this"
                    && name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    variables.push(name.to_string());
                }
            }
            TemplateElement::HelperBlock(block) => {
                let changes_context = matches!(block.name.as_name(), Some("each" | "with"));
                if !changes_context && let Some(body) = &block.template {
                    collect_root_variables(body, variables);
                }
                // `{{else}}` renders in the surrounding context.
                if let Some(inverse) = &block.inverse {
                    collect_root_variables(inverse, variables);
                }
            }
            TemplateElement::DecoratorBlock(block) | TemplateElement::PartialBlock(block) => {
                if let Some(body) = &block.template {
                    collect_root_variables(body, variables);
                }
            }
            _ => {}
        }
    }
}

/// Renders a registered template with the provided context data.
///
/// Takes a configured Handlebars instance and renders the specified template using
/// the provided data context. The output is automatically trimmed of leading and
/// trailing whitespace for cleaner results.
///
/// # Arguments
///
/// * `handlebars` - The configured Handlebars instance containing registered templates
/// * `template_name` - Name of the template to render (must be previously registered)
/// * `data` - Serializable data object providing values for template variables
///
/// # Returns
///
/// * `Result<String>` - The rendered template content as a trimmed string
///
/// # Errors
///
/// Returns an error if:
/// - The template name is not found in the registry
/// - Template rendering fails due to missing variables or syntax errors
/// - Data serialization fails
///
/// # Examples
///
/// ```rust
/// use code2prompt_core::template::{handlebars_setup, render_template};
/// use serde_json::json;
///
/// let handlebars = handlebars_setup("Hello {{name}}!", "greeting")?;
/// let data = json!({"name": "World"});
/// let output = render_template(&handlebars, "greeting", &data)?;
/// assert_eq!(output, "Hello World!");
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn render_template<T: Serialize>(
    handlebars: &Handlebars,
    template_name: &str,
    data: &T,
) -> Result<String> {
    let rendered = handlebars
        .render(template_name, data)
        .map_err(|e| anyhow!("Failed to render template: {}", e))?;
    Ok(rendered.trim().to_string())
}

/// Writes rendered template content to a file with buffered I/O.
///
/// Creates or overwrites a file at the specified path and writes the rendered
/// template content using a buffered writer for efficient I/O operations.
/// The file will be created if it doesn't exist, including any necessary parent directories.
///
/// # Arguments
///
/// * `output_path` - File system path where the content should be written
/// * `rendered` - The rendered template content to write to the file
///
/// # Returns
///
/// * `Result<()>` - Success indication or I/O error
///
/// # Errors
///
/// Returns an error if:
/// - The output path cannot be created or accessed
/// - File creation fails due to permissions or disk space
/// - Write operation fails
///
/// # Examples
///
/// ```rust,no_run
/// use code2prompt_core::template::write_to_file;
///
/// let content = "# Generated Report\n\nThis is the analysis output.";
/// write_to_file("output/report.md", content)?;
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn write_to_file(output_path: &str, rendered: &str) -> Result<()> {
    let path = std::path::Path::new(output_path);
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::File::create(path)?;
    let mut writer = std::io::BufWriter::new(file);
    write!(writer, "{}", rendered)?;
    Ok(())
}

/// Supported output formats for template rendering.
///
/// Defines the available output formats that templates can target, each optimized
/// for different use cases and consumption by various tools or systems.
///
/// The enum supports serde serialization/deserialization with lowercase string
/// representation for configuration files and JSON APIs.
#[derive(Default, Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    /// Markdown format optimized for LLM prompt generation with code blocks
    #[default]
    Markdown,
    /// JSON format for structured data consumption by APIs and tools
    Json,
    /// XML format for systems requiring explicit structured markup
    Xml,
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Markdown => write!(f, "markdown"),
            OutputFormat::Json => write!(f, "json"),
            OutputFormat::Xml => write!(f, "xml"),
        }
    }
}
