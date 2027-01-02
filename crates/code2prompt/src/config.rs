//! Configuration parsing and session creation utilities.
//!
//! This module handles the conversion of command-line arguments into
//! Code2PromptSession instances, consolidating all configuration parsing
//! logic in one place for better maintainability and separation of concerns.

use anyhow::{Context, Result};
use code2prompt_core::{
    configuration::{Code2PromptConfig, Code2PromptConfigBuilder, resolve_max_file_size},
    session::Code2PromptSession,
    sort::FileSortMethod,
    template::{OutputFormat, extract_undefined_variables},
    tokenizer::TokenizerType,
};
use inquire::Text;
use log::debug;
use std::path::PathBuf;

use crate::{
    args::{Cli, SelectionArgs, parse_branches},
    config_loader::ConfigSource,
};

pub fn selection_config(
    base: Option<&ConfigSource>,
    args: &SelectionArgs,
) -> Result<Code2PromptConfigBuilder> {
    let mut configuration = Code2PromptConfig::builder();

    let cfg = base.map(|b| &b.config);

    // Path: CLI overrides config, falling back to the current directory
    let path = args
        .path
        .clone()
        .or_else(|| cfg.and_then(|c| c.path.as_ref().map(PathBuf::from)))
        .unwrap_or_else(|| PathBuf::from("."));
    configuration.path(path);

    let (include, exclude) = match cfg {
        Some(c) if args.include.is_empty() && args.exclude.is_empty() => {
            (c.include_patterns.clone(), c.exclude_patterns.clone())
        }
        _ => (
            expand_comma_separated_patterns(&args.include),
            expand_comma_separated_patterns(&args.exclude),
        ),
    };

    let diff_branches = parse_branches("--git-diff-branch", &args.git_diff_branch)?
        .or_else(|| cfg.and_then(|c| parse_branch_argument(&c.diff_branches)));

    configuration
        .include_patterns(include)
        .exclude_patterns(exclude)
        .diff_branches(diff_branches)
        .no_ignore(args.no_ignore)
        .hidden(args.hidden)
        .follow_symlinks(args.follow_symlinks)
        .deselected(args.deselected || cfg.is_some_and(|c| c.deselected));
    Ok(configuration)
}

/// Unified session builder that merges configuration layering in one place
/// - base: Some(&ConfigSource) to use loaded config as defaults; None to use CLI defaults
/// - args: CLI arguments
/// - tui_mode: whether running in TUI mode (enables token map by default)
pub fn build_session(
    base: Option<&ConfigSource>,
    args: &Cli,
    tui_mode: bool,
) -> Result<Code2PromptSession> {
    let mut configuration = selection_config(base, &args.selection)?;
    let cfg = base.map(|b| &b.config);

    // Display options: CLI overrides config (logical-or semantics for booleans)
    let cfg_line_numbers = cfg.map(|c| c.line_numbers).unwrap_or(false);
    let cfg_absolute = cfg.map(|c| c.absolute_path).unwrap_or(false);
    let cfg_full_tree = cfg.map(|c| c.full_directory_tree).unwrap_or(false);
    configuration
        .line_numbers(args.line_numbers || cfg_line_numbers)
        .absolute_path(args.absolute_paths || cfg_absolute)
        .full_directory_tree(args.full_directory_tree || cfg_full_tree);

    // Output format: CLI overrides config
    let output_format = if let Some(output_format_str) = args.output_format {
        output_format_str
    } else if let Some(c) = cfg {
        c.output_format.unwrap_or(OutputFormat::Markdown)
    } else {
        OutputFormat::Markdown
    };
    configuration.output_format(output_format);

    // Sort method: CLI overrides config
    let sort_method = if let Some(sort_str) = args.sort {
        sort_str
    } else if let Some(c) = cfg {
        c.sort_method.unwrap_or(FileSortMethod::NameAsc)
    } else {
        FileSortMethod::NameAsc
    };
    configuration.sort_method(sort_method);

    // Tokenizer settings: CLI overrides config
    let tokenizer_type = if let Some(encoding) = args.encoding {
        encoding
    } else if let Some(c) = cfg {
        c.encoding.unwrap_or(TokenizerType::Cl100kBase)
    } else {
        TokenizerType::Cl100kBase
    };

    // Token format: CLI overrides config
    let token_format = if let Some(format) = args.token_format {
        format
    } else if let Some(c) = cfg {
        c.token_format
            .unwrap_or(code2prompt_core::tokenizer::TokenFormat::Format)
    } else {
        code2prompt_core::tokenizer::TokenFormat::Format
    };

    configuration
        .encoding(tokenizer_type)
        .token_format(token_format);

    // Template: CLI overrides config
    let (template_str, template_name) = if args.template.is_some() {
        parse_template(&args.template).inspect_err(|e| debug!("Failed to parse template: {e:#}"))?
    } else if let Some(c) = cfg {
        (
            c.template_str.clone().unwrap_or_default(),
            c.template_name
                .clone()
                .unwrap_or_else(|| "default".to_string()),
        )
    } else {
        ("".to_string(), "default".to_string())
    };

    configuration
        .template_str(template_str)
        .template_name(template_name);

    // Git options: CLI overrides config
    let log_branches = parse_branches("--git-log-branch", &args.git_log_branch)?
        .or_else(|| cfg.and_then(|c| parse_branch_argument(&c.log_branches)));

    let cfg_diff_enabled = cfg.map(|c| c.diff_enabled).unwrap_or(false);
    let cfg_token_map_enabled = cfg.map(|c| c.token_map_enabled).unwrap_or(false);

    let max_file_size =
        resolve_max_file_size(args.max_file_size.or_else(|| cfg.and_then(|c| c.max_file_size)));

    configuration
        .diff_enabled(args.diff || cfg_diff_enabled)
        .log_branches(log_branches)
        .no_codeblock(args.no_codeblock)
        .entity_map(args.entity_map)
        .compress(args.compress)
        .token_map_enabled(args.token_map || cfg_token_map_enabled || tui_mode)
        .max_file_size(max_file_size);

    // User variables and processor settings have no CLI flags, so they come from config
    if let Some(c) = cfg {
        configuration
            .user_variables(c.user_variables.clone())
            .processors(c.processors.clone());
    }

    let session = Code2PromptSession::new(configuration.build()?);
    Ok(session)
}

/// Parses the branch argument from command line options.
///
/// Takes an optional vector of strings and converts it to a tuple of two branch names
/// if exactly two branches are provided.
///
/// # Arguments
///
/// * `branch_arg` - An optional vector containing branch names
///
/// # Returns
///
/// * `Option<(String, String)>` - A tuple of (from_branch, to_branch) if two branches were provided, None otherwise
pub fn parse_branch_argument(branch_arg: &Option<Vec<String>>) -> Option<(String, String)> {
    match branch_arg {
        Some(branches) if branches.len() == 2 => Some((branches[0].clone(), branches[1].clone())),
        _ => None,
    }
}

/// Loads a template from a file path or returns default values.
///
/// # Arguments
///
/// * `template_arg` - An optional path to a template file
///
/// # Returns
///
/// * `Result<(String, String)>` - A tuple containing (template_content, template_name)
///   where template_name is "custom" for user-provided templates or "default" otherwise
pub fn parse_template(template_arg: &Option<PathBuf>) -> Result<(String, String)> {
    match template_arg {
        Some(path) => {
            let template_str = std::fs::read_to_string(path).with_context(|| {
                format!("Failed to load custom template file {}", path.display())
            })?;
            Ok((template_str, "custom".to_string()))
        }
        None => Ok(("".to_string(), "default".to_string())),
    }
}

/// Handles user-defined variables in the template and adds them to the session.
///
/// This function extracts undefined variables from the template and prompts
/// the user to provide values for them through interactive input.
///
/// # Arguments
///
/// * `session` - The Code2PromptSession to modify
/// * `template_content` - The template content string to analyze
///
/// # Returns
///
/// * `Result<()>` - An empty result indicating success or an error
pub fn handle_undefined_variables(
    session: &mut Code2PromptSession,
    template_content: &str,
) -> Result<()> {
    let undefined_variables = extract_undefined_variables(template_content);

    for var in undefined_variables.iter() {
        // Check if variable is already defined in user_variables
        if !session.config.user_variables.contains_key(var) {
            let prompt = format!("Enter value for '{}': ", var);
            let answer = Text::new(&prompt)
                .with_help_message("Fill user defined variable in template")
                .prompt()
                .unwrap_or_default();
            session.config.user_variables.insert(var.clone(), answer);
        }
    }

    Ok(())
}

/// Expands comma-separated patterns while preserving brace expansion patterns
///
/// This function handles the expansion of comma-separated include/exclude patterns
/// while being careful not to split patterns that contain brace expansion syntax.
///
/// # Arguments
///
/// * `patterns` - A vector of pattern strings that may contain comma-separated values
///
/// # Returns
///
/// * `Vec<String>` - A vector of individual patterns
fn expand_comma_separated_patterns(patterns: &[String]) -> Vec<String> {
    let mut expanded = Vec::new();

    for pattern in patterns {
        let mut start = 0;
        for end in pattern_separators(pattern)
            .into_iter()
            .chain([pattern.len()])
        {
            let trimmed = pattern[start..end].trim();
            if !trimmed.is_empty() {
                expanded.push(trimmed.to_string());
            }
            start = end + 1;
        }
    }

    expanded
}

fn pattern_separators(pattern: &str) -> Vec<usize> {
    let chars: Vec<_> = pattern.char_indices().collect();
    let mut open = Vec::new();
    let mut commas = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (pos, c) = chars[i];
        match c {
            // A path separator on Windows, an escape everywhere else
            '\\' if !std::path::is_separator('\\') => i += 1,
            '[' => {
                // The first member may be `]`, so look for the end after it
                let negated = matches!(chars.get(i + 1), Some((_, '!' | '^')));
                let from = i + 2 + usize::from(negated);
                if let Some(len) = chars.iter().skip(from).position(|&(_, c)| c == ']') {
                    i = from + len;
                }
            }
            ',' => commas.push(pos),
            // Only discard candidate separators once the brace is matched.
            '{' => open.push(commas.len()),
            '}' => {
                if let Some(start) = open.pop() {
                    commas.truncate(start);
                }
            }
            _ => {}
        }
        i += 1;
    }
    commas
}
