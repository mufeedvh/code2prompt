//! Data structures and application state management for the TUI.
//!
//! This module contains the core data structures that represent the application state,
//! including the main Model struct, tab definitions, message types for event handling,
//! and all state management submodules. It serves as the central state container
//! for the terminal user interface.

pub mod commands;
pub mod prompt_output;
pub mod settings;
pub mod statistics;
pub mod template;

pub use commands::*;
pub use prompt_output::*;
pub use settings::*;
pub use statistics::*;
pub use template::*;

use crate::utils::directory_contains_selected_files;
use code2prompt_core::session::Code2PromptSession;

mod composition;
pub use composition::*;
mod workflow;
pub use workflow::*;
#[cfg(feature = "entity-map")]
pub mod explorer;
#[cfg(feature = "entity-map")]
pub use explorer::{Explorer, GraphAction, GraphOptions, Snapshot};

/// Input mode for the FileTree tab
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTreeInputMode {
    Normal,
    Search,
}

/// Hierarchical file node for TUI display with proper parent-child relationships
#[derive(Debug, Clone)]
pub struct DisplayFileNode {
    pub path: std::path::PathBuf,
    pub name: String,
    pub is_directory: bool,
    pub is_expanded: bool,
    pub level: usize,
    pub children_loaded: bool,
    pub children: Vec<DisplayFileNode>,
}

impl DisplayFileNode {
    pub fn new(path: std::path::PathBuf, level: usize) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());

        let is_directory = path.is_dir();

        Self {
            path,
            name,
            is_directory,
            is_expanded: false,
            level,
            children_loaded: false,
            children: Vec::new(),
        }
    }

    /// Find a node by path in the tree (recursive)
    pub fn find_node_mut(&mut self, target_path: &std::path::Path) -> Option<&mut DisplayFileNode> {
        if self.path == target_path {
            return Some(self);
        }

        for child in &mut self.children {
            if let Some(found) = child.find_node_mut(target_path) {
                return Some(found);
            }
        }

        None
    }

    /// Load children for this directory node
    pub fn load_children(
        &mut self,
        session: &mut code2prompt_core::session::Code2PromptSession,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_directory || self.children_loaded {
            return Ok(());
        }

        self.children.clear();

        // Use ignore crate to respect gitignore
        use ignore::WalkBuilder;
        let walker = WalkBuilder::new(&self.path)
            .max_depth(Some(1))
            .hidden(!session.config.hidden)
            .git_ignore(!session.config.no_ignore)
            .build();

        for entry in walker {
            let entry = entry?;
            let path = entry.path();

            if path == self.path {
                continue; // Skip self
            }

            let mut child = DisplayFileNode::new(path.to_path_buf(), self.level + 1);

            // Auto-expand if contains selected files
            if child.is_directory && directory_contains_selected_files(&child.path, session) {
                child.is_expanded = true;
            }

            self.children.push(child);
        }

        // Sort children: directories first, then alphabetically
        self.children
            .sort_by(|a, b| match (a.is_directory, b.is_directory) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.cmp(&b.name),
            });

        self.children_loaded = true;
        Ok(())
    }
}

/// Messages for updating the model
#[derive(Debug, Clone)]
pub enum Message {
    SwitchTab(Tab),
    MoveComponent(isize),
    ToggleComponent,
    ToggleMode,
    #[cfg(feature = "entity-map")]
    Graph(GraphAction),
    #[cfg(feature = "entity-map")]
    GraphReady(usize, Result<std::sync::Arc<Snapshot>, String>),
    #[cfg(feature = "entity-map")]
    GraphExport(Result<(Option<String>, String), String>),
    Quit,

    UpdateSearchQuery(String),
    ToggleFileSelection(usize),
    ExpandDirectory(usize),
    CollapseDirectory(usize),
    MoveTreeCursor(i32),
    RefreshFileTree,

    EnterSearchMode,
    ExitSearchMode,

    MoveSettingsCursor(i32),
    ToggleSetting(usize),
    CycleSetting(usize),

    RunAnalysis,
    AnalysisComplete(AnalysisResults),
    AnalysisError(String),

    CopyToClipboard,
    SaveToFile(String),
    ScrollOutput(i16),

    ShowStatisticsView(StatisticsView),
    ScrollStatistics(i16),

    SaveTemplate(String),
    ReloadTemplate,
    LoadTemplate,
    RefreshTemplates,

    SetTemplateFocus(TemplateFocus, FocusMode),
    SetTemplateFocusMode(FocusMode),
    TemplateEditorInput(ratatui::crossterm::event::KeyEvent),
    TemplatePickerMove(i32),

    VariableStartEditing(String),
    VariableInputChar(char),
    VariableInputBackspace,
    VariableInputEnter,
    VariableInputCancel,
    VariableNavigateUp,
    VariableNavigateDown,
}

/// Represents the overall state of the TUI application.
#[derive(Debug, Clone)]
pub struct Model {
    pub session: Code2PromptSession,
    pub current_tab: Tab,
    pub pages: [Tab; 4],
    pub composition: Composition,
    #[cfg(feature = "entity-map")]
    pub explorer: Explorer,
    pub should_quit: bool,
    pub file_tree_input_mode: FileTreeInputMode,
    pub file_tree_nodes: Vec<DisplayFileNode>,
    pub search_query: String,
    pub tree_cursor: usize,
    pub file_tree_scroll: u16,
    pub settings: SettingsState,
    pub statistics: StatisticsState,
    pub template: TemplateState,
    pub prompt_output: PromptOutputState,
    pub status_message: String,
}

impl Default for Model {
    fn default() -> Self {
        let config = code2prompt_core::configuration::Code2PromptConfig::default();
        let session = Code2PromptSession::new(config);

        Self::new(session)
    }
}

impl Model {
    pub fn new(session: Code2PromptSession) -> Self {
        let template = TemplateState::from_session(&session);
        let mut model = Model {
            session,
            current_tab: Tab::FileTree,
            pages: Tab::STEPS,
            composition: Composition::default(),
            #[cfg(feature = "entity-map")]
            explorer: Explorer::default(),
            should_quit: false,
            file_tree_input_mode: FileTreeInputMode::Normal,
            file_tree_nodes: Vec::new(),
            search_query: String::new(),
            tree_cursor: 0,
            file_tree_scroll: 0,
            settings: SettingsState::default(),
            statistics: StatisticsState::default(),
            template,
            prompt_output: PromptOutputState::default(),
            status_message: String::new(),
        };
        model.sync_managed();
        model
    }

    /// Get grouped settings for display
    pub fn get_settings_groups(&self) -> Vec<SettingsGroup> {
        crate::view::format_settings_groups(&self.session)
    }

    pub fn update(&self, message: Message) -> (Self, Cmd) {
        let mut next = self.clone();
        let cmd = next.apply(message);
        (next, cmd)
    }

    /// Apply one event in place so navigation does not clone the project tree.
    pub fn apply(&mut self, message: Message) -> Cmd {
        match message {
            Message::MoveComponent(delta) => {
                self.composition.cursor = self
                    .composition
                    .cursor
                    .saturating_add_signed(delta)
                    .min(Component::ALL.len() - 1);
                Cmd::None
            }
            Message::ToggleComponent => {
                self.toggle_component();
                Cmd::None
            }
            Message::ToggleMode => {
                self.toggle_mode();
                Cmd::None
            }
            #[cfg(feature = "entity-map")]
            Message::Graph(action) => self.graph_action(action),
            #[cfg(feature = "entity-map")]
            Message::GraphReady(revision, result) => {
                if revision == self.explorer.revision {
                    self.explorer.loading = false;
                    match result {
                        Ok(snapshot) => {
                            for (browser, nodes) in
                                self.explorer.browsers.iter_mut().zip(&snapshot.nodes)
                            {
                                browser.search(nodes, String::new());
                            }
                            self.status_message = format!(
                                "{} files · {} functions",
                                snapshot.nodes[0].len(),
                                snapshot.nodes[1].len()
                            );
                            self.explorer.snapshot = Some(snapshot);
                        }
                        Err(error) => {
                            self.status_message = error.clone();
                            self.explorer.error = Some(error);
                        }
                    }
                }
                Cmd::None
            }
            #[cfg(feature = "entity-map")]
            Message::GraphExport(result) => match result {
                Ok((Some(filename), content)) => Cmd::SaveToFile { filename, content },
                Ok((None, content)) => Cmd::CopyToClipboard(content),
                Err(error) => {
                    self.status_message = error;
                    Cmd::None
                }
            },
            Message::Quit => {
                self.should_quit = true;
                self.status_message = "Goodbye!".to_string();
                Cmd::None
            }

            Message::SwitchTab(tab) => {
                self.current_tab = tab;
                self.pages[tab.step()] = tab;
                self.status_message.clear();
                #[cfg(feature = "entity-map")]
                if matches!(tab, Tab::Imports | Tab::Calls) {
                    return self.ensure_graph();
                }
                Cmd::None
            }

            Message::RefreshFileTree => {
                #[cfg(feature = "entity-map")]
                self.invalidate_graph();
                self.status_message = "Refreshing file tree...".to_string();
                Cmd::RefreshFileTree
            }

            Message::UpdateSearchQuery(query) => {
                self.search_query = query;
                self.tree_cursor = 0; // Reset cursor when search changes
                self.file_tree_scroll = 0; // Reset scroll when search changes
                Cmd::None
            }

            Message::EnterSearchMode => {
                self.file_tree_input_mode = FileTreeInputMode::Search;
                self.status_message = "Search mode - Type to search, Esc to exit".to_string();
                Cmd::None
            }

            Message::ExitSearchMode => {
                self.file_tree_input_mode = FileTreeInputMode::Normal;
                self.status_message = "Exited search mode".to_string();
                Cmd::None
            }

            Message::MoveTreeCursor(delta) => {
                let visible_nodes = crate::utils::get_visible_nodes(
                    &self.file_tree_nodes,
                    &self.search_query,
                    &mut self.session,
                );
                let visible_count = visible_nodes.len();

                if visible_count > 0 {
                    let new_cursor = if delta > 0 {
                        (self.tree_cursor + delta as usize).min(visible_count - 1)
                    } else {
                        self.tree_cursor.saturating_sub((-delta) as usize)
                    };
                    self.tree_cursor = new_cursor;
                }
                Cmd::None
            }

            Message::MoveSettingsCursor(delta) => {
                let settings_count = self.settings.get_settings_items(&self.session).len();
                if settings_count > 0 {
                    let new_cursor = if delta > 0 {
                        (self.settings.settings_cursor + delta as usize).min(settings_count - 1)
                    } else {
                        self.settings
                            .settings_cursor
                            .saturating_sub((-delta) as usize)
                    };
                    self.settings.settings_cursor = new_cursor;
                }
                Cmd::None
            }

            Message::ToggleFileSelection(index) => {
                let visible_nodes = crate::utils::get_visible_nodes(
                    &self.file_tree_nodes,
                    &self.search_query,
                    &mut self.session,
                );

                if let Some(display_node) = visible_nodes.get(index) {
                    let node_path = display_node.node.path.clone();
                    let name = display_node.node.name.clone();
                    let is_directory = display_node.node.is_directory;
                    let current = display_node.is_selected;

                    // Convert to relative path for session
                    let relative_path =
                        if let Ok(rel) = node_path.strip_prefix(&self.session.config.path) {
                            rel.to_path_buf()
                        } else {
                            node_path.clone()
                        };

                    // Update session selection state (single source of truth)
                    self.session.toggle_file_selection(relative_path);

                    let action = if current { "Deselected" } else { "Selected" };
                    let extra = if is_directory { " (and contents)" } else { "" };
                    self.status_message = format!("{} {}{}", action, name, extra);
                }
                Cmd::None
            }

            Message::ExpandDirectory(index) => {
                let visible_nodes = crate::utils::get_visible_nodes(
                    &self.file_tree_nodes,
                    &self.search_query,
                    &mut self.session,
                );

                if let Some(display_node) = visible_nodes.get(index)
                    && display_node.node.is_directory
                {
                    let node_path = display_node.node.path.clone();
                    let name = display_node.node.name.clone();

                    // Ensure the path exists in the tree first
                    if let Err(e) = crate::utils::ensure_path_exists_in_tree(
                        &mut self.file_tree_nodes,
                        &node_path,
                        &mut self.session,
                    ) {
                        self.status_message =
                            format!("Failed to ensure path exists for {}: {}", name, e);
                        return Cmd::None;
                    }

                    // Find and expand the node in the tree
                    let mut found = false;
                    for root_node in &mut self.file_tree_nodes {
                        if let Some(node) = root_node.find_node_mut(&node_path) {
                            if !node.is_expanded {
                                node.is_expanded = true;
                                // Load children if not already loaded
                                if !node.children_loaded
                                    && let Err(e) = node.load_children(&mut self.session)
                                {
                                    self.status_message =
                                        format!("Failed to load children for {}: {}", name, e);
                                    return Cmd::None;
                                }
                                self.status_message = format!("Expanded {}", name);
                            } else {
                                self.status_message = format!("{} is already expanded", name);
                            }
                            found = true;
                            break;
                        }
                    }

                    if !found {
                        self.status_message = format!("Could not find directory {}", name);
                    }
                }
                Cmd::None
            }

            Message::CollapseDirectory(index) => {
                let visible_nodes = crate::utils::get_visible_nodes(
                    &self.file_tree_nodes,
                    &self.search_query,
                    &mut self.session,
                );

                if let Some(display_node) = visible_nodes.get(index)
                    && display_node.node.is_directory
                {
                    let node_path = display_node.node.path.clone();
                    let name = display_node.node.name.clone();

                    // Find and collapse the node in the tree
                    let mut found = false;
                    for root_node in &mut self.file_tree_nodes {
                        if let Some(node) = root_node.find_node_mut(&node_path)
                            && node.is_expanded
                        {
                            node.is_expanded = false;
                            self.status_message = format!("Collapsed {}", name);
                            found = true;
                            break;
                        }
                    }

                    if !found {
                        self.status_message = format!("Could not find directory {}", name);
                    }
                }
                Cmd::None
            }

            Message::ToggleSetting(index) | Message::CycleSetting(index) => {
                let items = self.settings.get_settings_items(&self.session);
                let Some(item) = items.get(index) else {
                    self.status_message = format!("Invalid setting index: {index}");
                    return Cmd::None;
                };
                let action = if matches!(message, Message::ToggleSetting(_)) {
                    SettingAction::Toggle
                } else {
                    SettingAction::Cycle
                };
                let name = self
                    .settings
                    .update_setting_by_key(&mut self.session, item.key, action);
                if item.key == SettingKey::OutputFormat {
                    self.sync_managed();
                }
                self.status_message = format!("Updated {name}");
                if matches!(
                    item.key,
                    SettingKey::HiddenFiles | SettingKey::NoIgnore | SettingKey::FollowSymlinks
                ) {
                    #[cfg(feature = "entity-map")]
                    self.invalidate_graph();
                    return Cmd::RefreshFileTree;
                }
                Cmd::None
            }

            Message::RunAnalysis => {
                if !self.prompt_output.analysis_in_progress {
                    self.prompt_output.result = None;
                    self.statistics.components.clear();
                    self.statistics.token_map_entries.clear();
                    self.statistics.extension_stats.clear();
                    self.prompt_output.analysis_in_progress = true;
                    self.prompt_output.analysis_error = None;
                    self.status_message = "Running analysis...".to_string();
                    self.current_tab = Tab::PromptOutput; // Switch to output tab

                    Cmd::RunAnalysis {
                        template_content: if self.template.uses_automatic_template {
                            self.composition.managed(&self.session)
                        } else {
                            self.template.get_template_content().to_string()
                        },
                        user_variables: self.template.variables.user_variables.clone(),
                    }
                } else {
                    self.status_message = "Analysis already in progress...".to_string();
                    Cmd::None
                }
            }

            Message::AnalysisComplete(results) => {
                self.prompt_output.analysis_in_progress = false;
                self.statistics.components = results.components;
                self.statistics.extension_stats = results.extension_stats;
                self.statistics.token_map_entries = results.token_map_entries;
                // Reset output scroll so the new content starts at the top.
                self.prompt_output.output_scroll = 0;

                let tokens = results.rendered.token_count;
                let file_count = results.rendered.files.len();
                self.prompt_output.format = Some(results.format);
                self.prompt_output.result = Some(results.rendered.into());
                self.status_message =
                    format!("Analysis complete! {} tokens, {} files", tokens, file_count);
                Cmd::None
            }

            Message::AnalysisError(error) => {
                self.prompt_output.analysis_in_progress = false;
                self.prompt_output.analysis_error = Some(error.clone());
                self.status_message = format!("Analysis failed: {}", error);
                Cmd::None
            }

            Message::CopyToClipboard => {
                if let Some(result) = &self.prompt_output.result {
                    Cmd::CopyToClipboard(result.prompt.clone())
                } else {
                    self.status_message = "No prompt to copy".to_string();
                    Cmd::None
                }
            }

            Message::SaveToFile(filename) => {
                if let Some(result) = &self.prompt_output.result {
                    Cmd::SaveToFile {
                        filename,
                        content: result.prompt.clone(),
                    }
                } else {
                    self.status_message = "No prompt to save".to_string();
                    Cmd::None
                }
            }

            Message::ScrollOutput(delta) => {
                // Apply delta only; widgets will clamp based on actual viewport.
                let new_scroll = if delta < 0 {
                    self.prompt_output
                        .output_scroll
                        .saturating_sub((-delta) as u16)
                } else {
                    self.prompt_output
                        .output_scroll
                        .saturating_add(delta as u16)
                };
                self.prompt_output.output_scroll = new_scroll;
                Cmd::None
            }

            Message::ShowStatisticsView(view) => {
                self.statistics.view = view;
                self.statistics.scroll = 0;
                self.status_message = format!("Switched to {} view", self.statistics.view.as_str());
                Cmd::None
            }

            Message::ScrollStatistics(delta) => {
                let new_scroll = if delta < 0 {
                    self.statistics.scroll.saturating_sub((-delta) as u16)
                } else {
                    self.statistics.scroll.saturating_add(delta as u16)
                };
                self.statistics.scroll = new_scroll;
                Cmd::None
            }

            Message::SaveTemplate(filename) => {
                let content = self.template.get_template_content().to_string();
                self.status_message = "Saving template...".to_string();
                Cmd::SaveTemplate { filename, content }
            }

            Message::ReloadTemplate => {
                if !self.template.uses_automatic_template {
                    self.toggle_mode();
                } else {
                    self.sync_managed();
                }
                self.status_message = "Reloaded template".to_string();
                Cmd::None
            }

            Message::LoadTemplate => {
                let result = self.template.load_selected_template();
                match result {
                    Ok(template_name) => {
                        self.template.sync_variables_with_template();
                        self.template.set_focus(TemplateFocus::Editor);
                        self.status_message = format!("Loaded template: {}", template_name);
                    }
                    Err(e) => {
                        self.status_message = format!("Failed to load template: {}", e);
                    }
                }
                Cmd::None
            }

            Message::RefreshTemplates => {
                self.template.picker.refresh();
                self.status_message = "Templates refreshed".to_string();
                Cmd::None
            }

            Message::SetTemplateFocus(focus, mode) => {
                if mode == FocusMode::EditingTemplate && self.template.uses_automatic_template {
                    self.toggle_mode();
                }
                self.template.set_focus(focus);
                self.template.set_focus_mode(mode);
                if mode == crate::model::template::FocusMode::EditingVariable {
                    self.template.variables.move_to_first_missing_variable();
                }
                self.status_message = format!("Template focus: {:?} ({:?})", focus, mode);
                Cmd::None
            }

            Message::SetTemplateFocusMode(mode) => {
                self.template.set_focus_mode(mode);
                self.status_message = format!("Template mode: {:?}", mode);
                Cmd::None
            }

            Message::TemplateEditorInput(key) => {
                let content_changed = self.template.editor.editor.input(key);
                self.template.editor.sync_content_from_textarea();
                self.template.editor.validate_template();
                self.template.sync_variables_with_template();
                if content_changed {
                    self.template.uses_automatic_template = false;
                }
                Cmd::None
            }

            Message::TemplatePickerMove(delta) => {
                if delta > 0 {
                    self.template.picker.move_cursor_down();
                } else {
                    self.template.picker.move_cursor_up();
                }
                Cmd::None
            }

            Message::VariableStartEditing(var_name) => {
                self.template.variables.editing_variable = Some(var_name.clone());
                self.template.variables.show_variable_input = true;
                self.template.variables.variable_input_content.clear();
                self.status_message = format!("Editing variable: {}", var_name);
                Cmd::None
            }

            Message::VariableInputChar(c) => {
                self.template.variables.add_char_to_input(c);
                Cmd::None
            }

            Message::VariableInputBackspace => {
                self.template.variables.remove_char_from_input();
                Cmd::None
            }

            Message::VariableInputEnter => {
                if let Some((var_name, value)) = self.template.variables.finish_editing() {
                    self.status_message = format!("Set {} = {}", var_name, value);
                    self.template.sync_variables_with_template();
                }
                Cmd::None
            }

            Message::VariableInputCancel => {
                self.template.variables.cancel_editing();
                self.status_message = "Cancelled variable editing".to_string();
                Cmd::None
            }

            Message::VariableNavigateUp => {
                if self.template.variables.cursor > 0 {
                    self.template.variables.cursor -= 1;
                }
                Cmd::None
            }

            Message::VariableNavigateDown => {
                let variables = self.template.get_organized_variables();
                if self.template.variables.cursor < variables.len().saturating_sub(1) {
                    self.template.variables.cursor += 1;
                }
                Cmd::None
            }
        }
    }
}
