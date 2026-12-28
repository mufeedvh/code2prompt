//! Template Editor sub-widget.
//!
//! This widget provides an editable text area for template content with validation.

use crate::model::template::EditorState;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders},
};

/// Template Editor sub-widget
pub struct TemplateEditorWidget;

impl TemplateEditorWidget {
    pub fn new() -> Self {
        Self
    }

    /// Render the template editor
    pub fn render(
        &self,
        area: Rect,
        buf: &mut Buffer,
        state: &mut EditorState,
        is_focused: bool,
        has_missing_vars: bool,
        shortcuts: bool,
    ) {
        // Determine border style based on validation and focus
        let border_style = if is_focused {
            Style::default().fg(Color::Yellow) // Focused
        } else {
            Style::default().fg(Color::Rgb(139, 69, 19)) // Brown for normal
        };

        // Create title with validation status
        let mut title = crate::widgets::shortcut_label("editor", shortcuts);
        title.spans.insert(0, Span::raw("Template ").white());
        title.push_span(if !state.is_valid {
            Span::raw(format!(" (SYNTAX ERROR: {})", state.validation_message)).red()
        } else if has_missing_vars {
            Span::raw(" (MISSING VARIABLES)").red()
        } else {
            Span::raw(" (VALID)").green()
        });
        // Configure TextArea
        let mut textarea = state.editor.clone();
        textarea.set_block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(border_style),
        );

        // Set cursor and text styles based on focus and validation
        if is_focused {
            textarea.set_cursor_line_style(Style::default().add_modifier(Modifier::UNDERLINED));
            textarea.set_cursor_style(Style::default().fg(Color::Yellow));
        }

        // Set text color - always use brown highlight for invalid, white for valid
        if !state.is_valid || has_missing_vars {
            textarea.set_style(Style::default().fg(Color::Rgb(139, 69, 19))); // Brown highlight
        } else {
            textarea.set_style(Style::default().fg(Color::White));
        }

        // Render the TextArea
        Widget::render(&textarea, area, buf);
    }
}

impl Default for TemplateEditorWidget {
    fn default() -> Self {
        Self::new()
    }
}
