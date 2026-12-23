//! Prompt output state management for the TUI application.
//!
//! This module contains the prompt output state and related functionality
//! for managing generated prompts and analysis results in the TUI.
use code2prompt_core::analysis::{TokenMapEntry, TokenMapOptions};
use code2prompt_core::session::{Code2PromptSession, RenderedPrompt};

/// Prompt output state containing all prompt output related data
///
/// This struct stores the complete RenderedPrompt from the Core, preserving
/// all context (files, directory_name, model_info, etc.) as a Single Source of Truth.
#[derive(Default, Debug, Clone)]
pub struct PromptOutputState {
    /// The complete rendered prompt result from the Core
    pub result: Option<RenderedPrompt>,
    pub analysis_in_progress: bool,
    pub analysis_error: Option<String>,
    pub output_scroll: u16,
}

/// Results from code2prompt analysis
///
/// Contains the complete RenderedPrompt from generation plus additional
/// statistics derived from the same loaded session.
#[derive(Debug, Clone)]
pub struct AnalysisResults {
    /// The complete rendered prompt result
    pub rendered: RenderedPrompt,
    /// Token map entries for statistics
    pub token_map_entries: Vec<TokenMapEntry>,
    pub extension_stats: Vec<(String, usize, usize)>,
}

impl AnalysisResults {
    pub fn new(session: &Code2PromptSession, rendered: RenderedPrompt) -> Self {
        // Only the background session has the files loaded by generate_prompt().
        let (token_map_entries, extension_stats) = session
            .contextual_analysis(&rendered)
            .map(|analysis| {
                let entries = analysis.token_map(TokenMapOptions {
                    max_lines: 50,
                    min_percent: 0.5,
                });
                (
                    entries,
                    super::StatisticsState::aggregate_by_extension(&analysis),
                )
            })
            .unwrap_or_default();
        Self {
            rendered,
            token_map_entries,
            extension_stats,
        }
    }
}
