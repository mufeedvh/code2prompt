//! Template editor state management.
//!
//! This module contains the state and logic for the template editor component,
//! including TextArea management, validation, and content synchronization.

use code2prompt_core::template::{OutputFormat, extract_root_variables};
use ratatui_textarea::{CursorMove, TextArea};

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

    /// Validate the draft and keep the last valid variable list during incomplete edits.
    pub fn analyze_template_variables(&mut self) {
        match extract_root_variables(&self.content) {
            Ok(mut variables) => {
                variables.sort_unstable();
                variables.dedup();
                self.template_variables = variables;
                self.is_valid = true;
                self.validation_message.clear();
            }
            Err(error) => {
                self.is_valid = false;
                self.validation_message = error.to_string();
            }
        }
    }

    /// Get all variables found in the template
    pub fn get_template_variables(&self) -> &[String] {
        &self.template_variables
    }

    /// Refresh validation and variable state for the current content.
    pub fn validate_template(&mut self) {
        self.analyze_template_variables();
    }

    /// Get current template content
    pub fn get_content(&self) -> &str {
        &self.content
    }
}
