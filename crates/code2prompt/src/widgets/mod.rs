//! Widget components for the TUI interface.
//!
//! This module contains all the widget implementations using Ratatui's native widget system.
//! Each widget is responsible for rendering a specific part of the UI and managing its own state.

pub mod file_selection;
pub mod output;
pub mod settings;
pub mod statistics_by_extension;
pub mod statistics_overview;
pub mod statistics_token_map;
pub mod template;

pub use file_selection::FileSelectionWidget;
pub use output::OutputWidget;
pub use settings::SettingsWidget;
pub use statistics_by_extension::StatisticsByExtensionWidget;
pub use statistics_overview::StatisticsOverviewWidget;
pub use statistics_token_map::StatisticsTokenMapWidget;
pub use template::TemplateWidget;

pub fn shortcut_label(label: &'static str, active: bool) -> ratatui::text::Line<'static> {
    use ratatui::prelude::*;
    if !active {
        return Line::raw(label).white();
    }
    let (key, rest) = label.split_at(label.chars().next().map_or(0, char::len_utf8));
    Line::from(vec![Span::raw(key).red().bold(), Span::raw(rest).white()])
}

pub mod composition;
#[cfg(feature = "entity-map")]
pub mod explorer;
