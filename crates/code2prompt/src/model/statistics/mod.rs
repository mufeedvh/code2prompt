//! Statistics state management for the TUI application.
//!
//! This module contains the statistics state and related functionality,
//! including different statistics views and their management.

pub mod types;

use code2prompt_core::analysis::{CodebaseAnalysis, TokenMapEntry};
use code2prompt_core::session::Code2PromptSession;

use crate::model::DisplayFileNode;
pub use types::*;

/// Statistics state containing all statistics-related data
#[derive(Debug, Clone)]
pub struct StatisticsState {
    pub components: Vec<(&'static str, usize)>,
    pub view: StatisticsView,
    pub scroll: u16,
    pub token_map_entries: Vec<TokenMapEntry>,
    pub extension_stats: Vec<(String, usize, usize)>,
    pub selected_count: usize,
    pub eligible_count: usize,
}

impl Default for StatisticsState {
    fn default() -> Self {
        StatisticsState {
            components: Vec::new(),
            view: StatisticsView::Overview,
            scroll: 0,
            token_map_entries: Vec::new(),
            extension_stats: Vec::new(),
            selected_count: 0,
            eligible_count: 0,
        }
    }
}

impl StatisticsState {
    /// Count both totals over the same tree, including loaded children of collapsed nodes.
    pub fn refresh_counts(&mut self, session: &mut Code2PromptSession, nodes: &[DisplayFileNode]) {
        self.selected_count = 0;
        self.eligible_count = 0;
        self.count_nodes(session, nodes);
    }

    fn count_nodes(&mut self, session: &mut Code2PromptSession, nodes: &[DisplayFileNode]) {
        for node in nodes {
            if node.is_directory {
                self.count_nodes(session, &node.children);
            } else {
                let path = node
                    .path
                    .strip_prefix(&session.config.path)
                    .unwrap_or(&node.path);
                self.eligible_count += 1;
                self.selected_count += usize::from(session.is_file_selected(path));
            }
        }
    }

    /// Count selected files using session-based approach
    pub fn count_selected_files(session: &mut Code2PromptSession) -> usize {
        session.get_selected_files().unwrap_or_default().len()
    }

    /// Count total files in the tree nodes
    pub fn count_total_files(nodes: &[DisplayFileNode]) -> usize {
        fn rec(n: &DisplayFileNode) -> usize {
            if !n.is_directory {
                1
            } else {
                n.children.iter().map(rec).sum()
            }
        }
        nodes.iter().map(rec).sum()
    }

    /// Aggregate tokens by file extension using a CodebaseAnalysis
    ///
    /// This method delegates to the analysis facade's by_extension() method.
    /// The caller can provide either a raw or contextual analysis depending on their needs.
    ///
    /// # Arguments
    ///
    /// * `analysis` - A CodebaseAnalysis instance (raw or contextual)
    ///
    /// # Returns
    ///
    /// * `Vec<(extension, tokens, file_count)>` - Aggregated statistics
    pub fn aggregate_by_extension(analysis: &CodebaseAnalysis) -> Vec<(String, usize, usize)> {
        let ext_stats = analysis.by_extension();

        // Convert to the format expected by the widget (extension, tokens, count)
        ext_stats
            .into_iter()
            .map(|stat| (stat.extension, stat.tokens, stat.file_count))
            .collect()
    }
}
