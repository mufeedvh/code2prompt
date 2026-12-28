//! Template editor state management.
//!
//! This module contains the state and logic for the template editor component,
//! including TextArea management, validation, and content synchronization.

use anyhow::{Result, anyhow};
use code2prompt_core::template::OutputFormat;
use ratatui_textarea::{CursorMove, TextArea};
use regex::Regex;
use std::collections::HashSet;

/// State for the template editor component
#[derive(Debug)]
pub struct EditorState {
    pub content: String,
    pub editor: TextArea<'static>,
    pub current_template_name: String,
    pub is_valid: bool,
    pub validation_message: String,
    pub template_variables: Vec<String>, // Variables found in template
}

impl Clone for EditorState {
    fn clone(&self) -> Self {
        let mut new_editor = TextArea::from(self.editor.lines().iter().map(|s| s.as_str()));
        new_editor.move_cursor(CursorMove::Jump(
            self.editor.cursor().0.try_into().unwrap_or(0),
            self.editor.cursor().1.try_into().unwrap_or(0),
        ));

        Self {
            content: self.content.clone(),
            editor: new_editor,
            current_template_name: self.current_template_name.clone(),
            is_valid: self.is_valid,
            validation_message: self.validation_message.clone(),
            template_variables: self.template_variables.clone(),
        }
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self::for_output_format(OutputFormat::Markdown)
    }
}

impl EditorState {
    /// Create an editor initialized with the automatic template for an output format.
    pub fn for_output_format(output_format: OutputFormat) -> Self {
        let template_key = match output_format {
            OutputFormat::Markdown => "default-markdown",
            OutputFormat::Json | OutputFormat::Xml => "default-xml",
        };
        let builtin =
            code2prompt_core::builtin_templates::BuiltinTemplates::get_template(template_key)
                .expect("default templates are embedded in the binary");

        Self::from_content(builtin.content, builtin.name)
    }

    /// Create an editor initialized with explicit template content.
    pub fn from_content(content: impl Into<String>, template_name: impl Into<String>) -> Self {
        let content = content.into();
        let editor = TextArea::from(content.lines());
        let mut state = Self {
            content,
            editor,
            current_template_name: template_name.into(),
            is_valid: true,
            validation_message: String::new(),
            template_variables: Vec::new(),
        };

        state.analyze_template_variables();
        state
    }

    /// Update content from TextArea and re-analyze variables
    pub fn sync_content_from_textarea(&mut self) {
        self.content = self.editor.lines().join("\n");
        self.analyze_template_variables();
    }

    /// Parse template content to extract all {{variable}} references
    pub fn analyze_template_variables(&mut self) {
        static TAG: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
            Regex::new(r"\{\{\s*(?:#each\s+(\w+)|(/each)|([a-zA-Z_]\w*))\s*\}\}").unwrap()
        });
        let mut found_vars = HashSet::new();
        let mut scopes = Vec::new();
        for cap in TAG.captures_iter(&self.content) {
            if let Some(collection) = cap.get(1) {
                scopes.push(collection.as_str());
            } else if cap.get(2).is_some() {
                scopes.pop();
            } else if let Some(var) = cap.get(3) {
                let name = var.as_str();
                if matches!(name, "else" | "this")
                    || (scopes.last() == Some(&"entities")
                        && matches!(
                            name,
                            "name" | "kind" | "signature" | "start_line" | "end_line"
                        ))
                {
                    continue;
                }
                found_vars.insert(name.to_owned());
            }
        }

        self.template_variables = found_vars.into_iter().collect();
        self.template_variables.sort();
    }

    /// Get all variables found in the template
    pub fn get_template_variables(&self) -> &[String] {
        &self.template_variables
    }

    /// Validate template syntax with enhanced Handlebars checking
    pub fn validate_template(&mut self) {
        // First check for balanced braces
        let open_count = self.content.matches("{{").count();
        let close_count = self.content.matches("}}").count();

        if open_count != close_count {
            self.is_valid = false;
            self.validation_message = format!(
                "Unbalanced braces: {} opening, {} closing",
                open_count, close_count
            );
            return;
        }

        // Try to compile the template with Handlebars
        match self.compile_template() {
            Ok(_) => {
                self.is_valid = true;
                self.validation_message = String::new();
            }
            Err(e) => {
                self.is_valid = false;
                self.validation_message = format!("Template syntax error: {}", e);
            }
        }
    }

    /// Attempt to compile the template to check for syntax errors
    fn compile_template(&self) -> Result<()> {
        let mut handlebars = handlebars::Handlebars::new();
        handlebars.set_strict_mode(false);

        handlebars
            .register_template_string("test", &self.content)
            .map_err(|e| anyhow!("Failed to compile template: {}", e))?;

        Ok(())
    }

    /// Get current template content
    pub fn get_content(&self) -> &str {
        &self.content
    }
}
