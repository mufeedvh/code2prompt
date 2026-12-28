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

use crate::model::{Model, StatisticsView, Tab, TemplateState};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph, Tabs},
};

/// Render a complete TUI frame from a model snapshot.
pub fn render(model: &Model, frame: &mut Frame) {
    let area = frame.area();

    // ~~~ Main layout ~~~
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tab bar
            Constraint::Min(0),    // Content
            Constraint::Length(3), // Status bar
        ])
        .split(area);

    // Tab bar
    render_tab_bar(model, frame, main_layout[0]);

    let (labels, selected) = model.page_labels();
    let body = if labels.len() > 1 {
        let [bar, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(main_layout[1]);
        frame.render_widget(
            Tabs::new(
                labels
                    .into_iter()
                    .map(|label| shortcut_label(label, model.page_shortcuts_active())),
            )
            .select(selected)
            .divider("  ")
            .highlight_style(Style::new().bold().underlined()),
            bar,
        );
        body
    } else {
        main_layout[1]
    };
    // Current tab content
    match model.current_tab {
        Tab::Components => composition::render(model, frame, body),
        #[cfg(feature = "entity-map")]
        Tab::Imports | Tab::Calls => explorer::render(model, frame, body),
        Tab::FileTree => {
            let widget = FileSelectionWidget::new(model);
            let mut state = ();
            frame.render_stateful_widget(widget, body, &mut state);
        }
        Tab::Settings => {
            let widget = SettingsWidget::new(model);
            let mut state = ();
            frame.render_stateful_widget(widget, body, &mut state);
        }
        Tab::Statistics => match model.statistics.view {
            StatisticsView::Components => composition::breakdown(model, frame, body),
            StatisticsView::Overview => {
                let widget = StatisticsOverviewWidget::new(model);
                frame.render_widget(widget, body);
            }
            StatisticsView::TokenMap => {
                let widget = StatisticsTokenMapWidget::new(model);
                let mut state = ();
                frame.render_stateful_widget(widget, body, &mut state);
            }
            StatisticsView::Extensions => {
                let widget = StatisticsByExtensionWidget::new(model);
                let mut state = ();
                frame.render_stateful_widget(widget, body, &mut state);
            }
        },
        Tab::Template => {
            let widget = TemplateWidget::new(model);
            let mut state = TemplateState::from_model(model);
            frame.render_stateful_widget(widget, body, &mut state);
        }
        Tab::PromptOutput => {
            let widget = OutputWidget::new(model);
            let mut state = ();
            frame.render_stateful_widget(widget, body, &mut state);
        }
    }

    // Status bar
    render_status_bar(model, frame, main_layout[2]);
}

fn render_tab_bar(model: &Model, frame: &mut Frame, area: Rect) {
    let tabs = if area.width >= 65 {
        ["1 Selection", "2 Composition", "3 Output", "4 Analysis"]
    } else {
        ["1 Files", "2 Compose", "3 Out", "4 Stats"]
    };
    let selected = model.current_tab.step();

    let tabs_widget = Tabs::new(tabs)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Code2Prompt ")
                .title_bottom(Line::from(" Tab Steps · [ ] Views ").right_aligned()),
        )
        .select(selected)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );

    frame.render_widget(tabs_widget, area);
}

fn render_status_bar(model: &Model, frame: &mut Frame, area: Rect) {
    let status_text = if !model.status_message.is_empty() {
        model.status_message.clone()
    } else {
        format!(
            "{} selected · {} template · Tab Steps · [ ] Views · Esc Quit",
            model.statistics.selected_count,
            if model.template.uses_automatic_template {
                "Generated"
            } else {
                "Custom"
            }
        )
    };

    let status_widget = Paragraph::new(status_text)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Cyan));
    frame.render_widget(status_widget, area);
}
