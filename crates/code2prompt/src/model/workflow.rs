//! Main workflow and nested pages.

use super::{FileTreeInputMode, Message, Model, StatisticsView};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    FileTree,
    #[cfg(feature = "entity-map")]
    Imports,
    #[cfg(feature = "entity-map")]
    Calls,
    Components,
    Settings,
    Template,
    PromptOutput,
    Statistics,
}

impl Tab {
    pub const STEPS: [Self; 4] = [
        Self::FileTree,
        Self::Components,
        Self::PromptOutput,
        Self::Statistics,
    ];
    pub const SELECTION: &'static [Self] = &[
        Self::FileTree,
        #[cfg(feature = "entity-map")]
        Self::Imports,
        #[cfg(feature = "entity-map")]
        Self::Calls,
    ];
    pub const COMPOSITION: &'static [Self] = &[Self::Components, Self::Settings, Self::Template];

    pub fn step(self) -> usize {
        match self {
            Self::Components | Self::Settings | Self::Template => 1,
            Self::PromptOutput => 2,
            Self::Statistics => 3,
            _ => 0,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::FileTree => "Files",
            #[cfg(feature = "entity-map")]
            Self::Imports => "Imports",
            #[cfg(feature = "entity-map")]
            Self::Calls => "Calls",
            Self::Components => "Components",
            Self::Settings => "Settings",
            Self::Template => "Template",
            Self::PromptOutput => "Output",
            Self::Statistics => "Analysis",
        }
    }
    pub fn pages(self) -> &'static [Self] {
        match self.step() {
            0 => Self::SELECTION,
            1 => Self::COMPOSITION,
            _ => &[],
        }
    }
}

impl Model {
    pub fn cycle_page(&self, delta: i8) -> Option<Message> {
        if self.current_tab == Tab::Statistics {
            return Some(Message::ShowStatisticsView(if delta > 0 {
                self.statistics.view.next()
            } else {
                self.statistics.view.prev()
            }));
        }
        let pages = self.current_tab.pages();
        let i = pages.iter().position(|&p| p == self.current_tab)?;
        let next = (i as isize + delta as isize).rem_euclid(pages.len() as isize) as usize;
        Some(Message::SwitchTab(pages[next]))
    }

    pub fn page_shortcuts_active(&self) -> bool {
        match self.current_tab {
            Tab::FileTree => self.file_tree_input_mode == FileTreeInputMode::Normal,
            Tab::Template => !self.template.is_in_editing_mode(),
            #[cfg(feature = "entity-map")]
            Tab::Imports | Tab::Calls => !self.explorer.browsers[self.graph_kind().unwrap()].typing,
            _ => true,
        }
    }

    pub fn page_shortcut(&self, key: char) -> Option<Message> {
        if !self.page_shortcuts_active() {
            return None;
        }
        let initial = key.to_ascii_uppercase();
        if self.current_tab == Tab::Statistics {
            return StatisticsView::ALL
                .into_iter()
                .find(|view| view.as_str().starts_with(initial))
                .map(Message::ShowStatisticsView);
        }
        self.current_tab
            .pages()
            .iter()
            .copied()
            .find(|page| page.label().starts_with(initial))
            .map(Message::SwitchTab)
    }

    pub fn page_labels(&self) -> (Vec<&'static str>, usize) {
        if self.current_tab == Tab::Statistics {
            let views = StatisticsView::ALL;
            return (
                views.iter().map(StatisticsView::as_str).collect(),
                views
                    .iter()
                    .position(|v| *v == self.statistics.view)
                    .unwrap(),
            );
        }
        let pages = self.current_tab.pages();
        (
            pages.iter().map(|p| p.label()).collect(),
            pages
                .iter()
                .position(|&p| p == self.current_tab)
                .unwrap_or_default(),
        )
    }
}
