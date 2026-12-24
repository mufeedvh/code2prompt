//! Terminal User Interface implementation.
//!
//! This module implements the complete TUI for code2prompt using ratatui and crossterm.
//! It provides a tabbed interface with file selection, settings configuration,
//! statistics viewing, and prompt output. The interface supports keyboard navigation,
//! file tree browsing, real-time analysis, and clipboard integration.

use anyhow::Result;
use code2prompt_core::session::Code2PromptSession;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    prelude::*,
    widgets::*,
};
use std::io::{Stdout, stdout};
use tokio::sync::mpsc;

use crate::clipboard::copy_to_clipboard;
use crate::model::{
    AnalysisResults, Cmd, FileTreeInputMode, Message, Model, StatisticsView, Tab, TemplateState,
    template::{FocusMode, TemplateFocus, VariableCategory},
};
use crate::utils::{save_template_to_custom_dir, save_to_file};
use crate::widgets::{
    FileSelectionWidget, OutputWidget, SettingsWidget, StatisticsByExtensionWidget,
    StatisticsOverviewWidget, StatisticsTokenMapWidget, TemplateWidget,
};

use crate::utils::build_file_tree_from_session;

pub struct TuiApp {
    model: Model,
    terminal: Terminal<CrosstermBackend<Stdout>>,
    message_tx: mpsc::UnboundedSender<Message>,
    message_rx: mpsc::UnboundedReceiver<Message>,
}

impl TuiApp {
    /// Create a new TUI application.
    ///
    /// Initializes the terminal and sets up the application state from the provided session.
    /// The initial file tree is requested via a `RefreshFileTree` message in `run()`.
    ///
    /// Returns an error if the terminal cannot be initialized.
    pub fn new(session: Code2PromptSession) -> Result<Self> {
        let terminal = init_terminal()?;
        let (message_tx, message_rx) = mpsc::unbounded_channel();
        let model = Model::new(session);

        Ok(Self {
            model,
            terminal,
            message_tx,
            message_rx,
        })
    }

    // ~~~ Event-Driven Main Loop ~~~
    pub async fn run(&mut self) -> Result<()> {
        // Initialize file tree
        self.handle_message(Message::RefreshFileTree)?;

        // crossterm's `read()` is blocking, so run it on a detached OS thread and forward
        // events over a channel. This lets the main loop sleep while the TUI is idle
        // instead of busy-polling and redrawing at full speed (issue #352). A detached
        // std thread is used rather than spawn_blocking so the process can still exit
        // even though this reader stays blocked in `read()`.
        enum AppEvent {
            Key(crossterm::event::KeyEvent),
            Resize,
        }

        let (event_tx, mut event_rx) = mpsc::unbounded_channel::<AppEvent>();
        std::thread::Builder::new()
            .name("tui-event-reader".to_string())
            .spawn(move || {
                loop {
                    match crossterm::event::read() {
                        Ok(crossterm::event::Event::Key(key))
                            if key.kind == crossterm::event::KeyEventKind::Press =>
                        {
                            if event_tx.send(AppEvent::Key(key)).is_err() {
                                break;
                            }
                        }
                        Ok(crossterm::event::Event::Resize(_, _)) => {
                            if event_tx.send(AppEvent::Resize).is_err() {
                                break;
                            }
                        }
                        Ok(_) => {}
                        Err(_) => break,
                    }
                }
            })?;

        // Initial render so the UI is visible before the first event arrives.
        let model = &self.model;
        self.terminal
            .draw(|frame| TuiApp::render_with_model(model, frame))?;

        loop {
            // Block until a terminal event or an internal message arrives; no polling, no sleep.
            let mut messages = Vec::new();

            enum Incoming {
                Event(Option<AppEvent>),
                Message(Option<Message>),
            }

            let incoming = tokio::select! {
                event = event_rx.recv() => Incoming::Event(event),
                message = self.message_rx.recv() => Incoming::Message(message),
            };

            match incoming {
                Incoming::Event(Some(AppEvent::Key(key))) => {
                    let ratatui_key = self.convert_crossterm_key(key);
                    if let Some(message) = Self::handle_key_event(&self.model, ratatui_key) {
                        messages.push(message);
                    }
                }
                // Resize just triggers the redraw below.
                Incoming::Event(Some(AppEvent::Resize)) => {}
                // Event reader stopped; no more terminal events can arrive.
                Incoming::Event(None) => break,
                Incoming::Message(Some(message)) => messages.push(message),
                // All internal senders dropped; nothing more can arrive.
                Incoming::Message(None) => break,
            }

            // Drain any remaining queued terminal events and coalesce them (e.g. fast scrolling).
            while let Ok(event) = event_rx.try_recv() {
                if let AppEvent::Key(key) = event {
                    let ratatui_key = self.convert_crossterm_key(key);
                    if let Some(message) = Self::handle_key_event(&self.model, ratatui_key) {
                        if let Some(last_message) = messages.last_mut()
                            && self.try_coalesce_messages(last_message, &message)
                        {
                            continue; // Message was coalesced
                        }
                        messages.push(message);
                    }
                }
            }

            // Handle internal messages (non-blocking)
            while let Ok(message) = self.message_rx.try_recv() {
                messages.push(message);
            }

            // Handle all messages
            for message in messages {
                self.handle_message(message)?;
            }

            if self.model.should_quit {
                break;
            }

            // Render the UI (borrow the model instead of cloning it every frame)
            let model = &self.model;
            self.terminal
                .draw(|frame| TuiApp::render_with_model(model, frame))?;
        }

        Ok(())
    }

    /// Render the TUI using the provided model and frame.
    ///
    /// This function handles the layout and rendering of all components based on the current state.
    /// It divides the terminal into sections for the tab bar, content area, and status bar,
    /// and renders the appropriate widgets for the active tab.
    ///
    /// # Arguments
    ///
    /// * `model` - The current application state model
    /// * `frame` - The frame to render the UI components onto
    ///
    fn render_with_model(model: &Model, frame: &mut Frame) {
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
        Self::render_tab_bar_static(model, frame, main_layout[0]);

        // Current tab content
        match model.current_tab {
            Tab::FileTree => {
                let widget = FileSelectionWidget::new(model);
                let mut state = ();
                frame.render_stateful_widget(widget, main_layout[1], &mut state);
            }
            Tab::Settings => {
                let widget = SettingsWidget::new(model);
                let mut state = ();
                frame.render_stateful_widget(widget, main_layout[1], &mut state);
            }
            Tab::Statistics => match model.statistics.view {
                StatisticsView::Overview => {
                    let widget = StatisticsOverviewWidget::new(model);
                    frame.render_widget(widget, main_layout[1]);
                }
                StatisticsView::TokenMap => {
                    let widget = StatisticsTokenMapWidget::new(model);
                    let mut state = ();
                    frame.render_stateful_widget(widget, main_layout[1], &mut state);
                }
                StatisticsView::Extensions => {
                    let widget = StatisticsByExtensionWidget::new(model);
                    let mut state = ();
                    frame.render_stateful_widget(widget, main_layout[1], &mut state);
                }
            },
            Tab::Template => {
                let widget = TemplateWidget::new(model);
                let mut state = TemplateState::from_model(model);
                frame.render_stateful_widget(widget, main_layout[1], &mut state);
            }
            Tab::PromptOutput => {
                let widget = OutputWidget::new(model);
                let mut state = ();
                frame.render_stateful_widget(widget, main_layout[1], &mut state);
            }
        }

        // Status bar
        Self::render_status_bar_static(model, frame, main_layout[2]);
    }

    /// Handle a key event and return an optional message.
    ///
    /// This function processes keyboard input, prioritizing search mode
    /// when active. It handles global shortcuts for tab switching and quitting,
    /// as well as delegating tab-specific key events to the appropriate handlers.
    /// # Arguments
    ///
    /// * `key` - The key event to handle.
    ///
    /// # Returns
    ///
    /// * `Option<Message>` - An optional message to be processed by the main loop.
    ///   
    fn handle_key_event(model: &Model, key: KeyEvent) -> Option<Message> {
        // Check if we're in search mode first - this takes priority over global shortcuts
        if model.file_tree_input_mode == FileTreeInputMode::Search
            && model.current_tab == Tab::FileTree
        {
            return Self::handle_file_tree_keys(model, key);
        }

        // Check if we're in template editing mode - ESC should exit editing mode, not quit app
        if model.current_tab == Tab::Template && model.template.is_in_editing_mode() {
            if key.code == KeyCode::Esc {
                return Some(Message::SetTemplateFocusMode(FocusMode::Normal));
            }
            // In editing modes, delegate to template handler
            return Self::handle_template_keys(model, key);
        }

        // Global shortcuts (only when not in search mode or template editing mode)
        match key.code {
            KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Some(Message::Quit);
            }
            KeyCode::Esc => return Some(Message::Quit),
            KeyCode::Char('1') => return Some(Message::SwitchTab(Tab::FileTree)),
            KeyCode::Char('2') => return Some(Message::SwitchTab(Tab::Settings)),
            KeyCode::Char('3') => return Some(Message::SwitchTab(Tab::Statistics)),
            KeyCode::Char('4') => return Some(Message::SwitchTab(Tab::Template)),
            KeyCode::Char('5') => return Some(Message::SwitchTab(Tab::PromptOutput)),
            KeyCode::Tab if !key.modifiers.contains(KeyModifiers::SHIFT) => {
                // Cycle through tabs: Selection -> Settings -> Statistics -> Template -> Output -> Selection
                let next_tab = match model.current_tab {
                    Tab::FileTree => Tab::Settings,
                    Tab::Settings => Tab::Statistics,
                    Tab::Statistics => Tab::Template,
                    Tab::Template => Tab::PromptOutput,
                    Tab::PromptOutput => Tab::FileTree,
                };
                return Some(Message::SwitchTab(next_tab));
            }
            KeyCode::BackTab | KeyCode::Tab if key.modifiers.contains(KeyModifiers::SHIFT) => {
                // Cycle through tabs in reverse: Selection <- Settings <- Statistics <- Template <- Output <- Selection
                let prev_tab = match model.current_tab {
                    Tab::FileTree => Tab::PromptOutput,
                    Tab::Settings => Tab::FileTree,
                    Tab::Statistics => Tab::Settings,
                    Tab::Template => Tab::Statistics,
                    Tab::PromptOutput => Tab::Template,
                };
                return Some(Message::SwitchTab(prev_tab));
            }
            _ => {}
        }

        // Tab-specific shortcuts
        let key = Self::vim_navigation_key(model, key);
        match model.current_tab {
            Tab::FileTree => Self::handle_file_tree_keys(model, key),
            Tab::Settings => Self::handle_settings_keys(model, key),
            Tab::Statistics => Self::handle_statistics_keys(key),
            Tab::Template => Self::handle_template_keys(model, key),
            Tab::PromptOutput => Self::handle_prompt_output_keys(model, key),
        }
    }

    /// Translate Vim-style navigation keys into the arrow and paging keys they stand for,
    /// so every tab handles them through its existing arrow, PgUp/PgDn and Home/End arms.
    ///
    /// `j`/`k` are Down/Up, `h`/`l` are Left/Right, `g`/`G` are Home/End and
    /// `Ctrl+d`/`Ctrl+u` are PgDn/PgUp. Callers must only use this outside search and
    /// editing modes, where letters are typed text. Any other key is returned unchanged.
    fn vim_navigation_key(model: &Model, key: KeyEvent) -> KeyEvent {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let code = match key.code {
            KeyCode::Char('d') if ctrl && !alt => KeyCode::PageDown,
            KeyCode::Char('u') if ctrl && !alt => KeyCode::PageUp,
            _ if ctrl || alt => return key,
            KeyCode::Char('j') => KeyCode::Down,
            KeyCode::Char('k') => KeyCode::Up,
            KeyCode::Char('h') => KeyCode::Left,
            // In the Template tab `l` already means "load the selected template".
            KeyCode::Char('l') if model.current_tab != Tab::Template => KeyCode::Right,
            KeyCode::Char('g') => KeyCode::Home,
            KeyCode::Char('G') => KeyCode::End,
            _ => return key,
        };
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn handle_file_tree_keys(model: &Model, key: KeyEvent) -> Option<Message> {
        // Pure logic in TUI - no direct widget calls (Elm/Redux pattern)
        if model.file_tree_input_mode == FileTreeInputMode::Search {
            match key.code {
                KeyCode::Esc => Some(Message::ExitSearchMode),
                KeyCode::Enter => {
                    // Apply search and exit search mode
                    Some(Message::ExitSearchMode)
                }
                KeyCode::Backspace => {
                    let mut query = model.search_query.clone();
                    query.pop();
                    Some(Message::UpdateSearchQuery(query))
                }
                KeyCode::Char(c) => {
                    let mut query = model.search_query.clone();
                    query.push(c);
                    Some(Message::UpdateSearchQuery(query))
                }
                _ => None,
            }
        } else {
            // Normal navigation mode
            match key.code {
                KeyCode::Up => Some(Message::MoveTreeCursor(-1)),
                KeyCode::Down => Some(Message::MoveTreeCursor(1)),
                KeyCode::PageUp => Some(Message::MoveTreeCursor(-10)),
                KeyCode::PageDown => Some(Message::MoveTreeCursor(10)),
                KeyCode::Home => Some(Message::MoveTreeCursor(-9999)),
                KeyCode::End => Some(Message::MoveTreeCursor(9999)),
                KeyCode::Char(' ') => Some(Message::ToggleFileSelection(model.tree_cursor)),
                KeyCode::Enter => Some(Message::RunAnalysis),
                KeyCode::Right => Some(Message::ExpandDirectory(model.tree_cursor)),
                KeyCode::Left => Some(Message::CollapseDirectory(model.tree_cursor)),
                KeyCode::Char('/') => Some(Message::EnterSearchMode),
                KeyCode::Char('s') | KeyCode::Char('S') => Some(Message::EnterSearchMode),
                KeyCode::Char('r') | KeyCode::Char('R') => Some(Message::RefreshFileTree),
                _ => None,
            }
        }
    }

    fn handle_settings_keys(model: &Model, key: KeyEvent) -> Option<Message> {
        match key.code {
            KeyCode::Up => Some(Message::MoveSettingsCursor(-1)),
            KeyCode::Down => Some(Message::MoveSettingsCursor(1)),
            KeyCode::Char(' ') => Some(Message::ToggleSetting(model.settings.settings_cursor)),
            KeyCode::Left | KeyCode::Right => {
                Some(Message::CycleSetting(model.settings.settings_cursor))
            }
            KeyCode::Enter => Some(Message::RunAnalysis),
            _ => None,
        }
    }

    fn handle_statistics_keys(key: KeyEvent) -> Option<Message> {
        match key.code {
            KeyCode::Enter => Some(Message::RunAnalysis),
            KeyCode::Left => Some(Message::CycleStatisticsView(-1)), // Previous view
            KeyCode::Right => Some(Message::CycleStatisticsView(1)), // Next view
            KeyCode::Up => Some(Message::ScrollStatistics(-1)),
            KeyCode::Down => Some(Message::ScrollStatistics(1)),
            KeyCode::PageUp => Some(Message::ScrollStatistics(-5)),
            KeyCode::PageDown => Some(Message::ScrollStatistics(5)),
            KeyCode::Home => Some(Message::ScrollStatistics(-9999)),
            KeyCode::End => Some(Message::ScrollStatistics(9999)),
            _ => None,
        }
    }

    fn handle_template_keys(model: &Model, key: KeyEvent) -> Option<Message> {
        let is_in_editing_mode = model.template.is_in_editing_mode();
        let current_focus = model.template.get_focus();

        // Handle ESC key to exit editing modes
        if key.code == KeyCode::Esc && is_in_editing_mode {
            return Some(Message::SetTemplateFocusMode(FocusMode::Normal));
        }

        if is_in_editing_mode {
            match current_focus {
                TemplateFocus::Editor => {
                    return Some(Message::TemplateEditorInput(key));
                }
                TemplateFocus::Variables => {
                    if model.template.variables.is_editing() {
                        // Currently editing a variable value
                        match key.code {
                            KeyCode::Char(c) => return Some(Message::VariableInputChar(c)),
                            KeyCode::Backspace => return Some(Message::VariableInputBackspace),
                            KeyCode::Enter => return Some(Message::VariableInputEnter),
                            KeyCode::Esc => return Some(Message::VariableInputCancel),
                            _ => return None,
                        }
                    } else {
                        // Navigating variables list
                        match Self::vim_navigation_key(model, key).code {
                            KeyCode::Up => return Some(Message::VariableNavigateUp),
                            KeyCode::Down => return Some(Message::VariableNavigateDown),
                            KeyCode::Enter | KeyCode::Char(' ') => {
                                // Start editing the current variable
                                let variables = model.template.get_organized_variables();
                                if let Some(var) = variables.get(model.template.variables.cursor)
                                    && var.category == VariableCategory::Missing
                                {
                                    return Some(Message::VariableStartEditing(var.name.clone()));
                                }
                                return None;
                            }
                            _ => return None,
                        }
                    }
                }
                _ => {}
            }
        }

        // Normal mode: Handle global shortcuts and focus switching
        match key.code {
            KeyCode::Char('e') | KeyCode::Char('E') => {
                return Some(Message::SetTemplateFocus(
                    TemplateFocus::Editor,
                    FocusMode::EditingTemplate,
                ));
            }
            KeyCode::Char('v') | KeyCode::Char('V') => {
                return Some(Message::SetTemplateFocus(
                    TemplateFocus::Variables,
                    FocusMode::EditingVariable,
                ));
            }
            KeyCode::Char('p') | KeyCode::Char('P') => {
                return Some(Message::SetTemplateFocus(
                    TemplateFocus::Picker,
                    FocusMode::Normal,
                ));
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                // Save template with timestamp
                let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
                let filename = format!("custom_template_{}", timestamp);
                return Some(Message::SaveTemplate(filename));
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                // Reload default template
                return Some(Message::ReloadTemplate);
            }
            KeyCode::Enter => {
                // Run analysis
                return Some(Message::RunAnalysis);
            }
            _ => {}
        }

        // Handle input for focused component in normal mode
        if current_focus == TemplateFocus::Picker {
            match key.code {
                KeyCode::Up => return Some(Message::TemplatePickerMove(-1)),
                KeyCode::Down => return Some(Message::TemplatePickerMove(1)),
                KeyCode::Enter | KeyCode::Char('l') | KeyCode::Char('L') | KeyCode::Char(' ') => {
                    return Some(Message::LoadTemplate);
                }
                KeyCode::Char('r') | KeyCode::Char('R') => {
                    return Some(Message::RefreshTemplates);
                }
                _ => {}
            }
        }

        None
    }

    fn handle_prompt_output_keys(model: &Model, key: KeyEvent) -> Option<Message> {
        match key.code {
            KeyCode::Up => Some(Message::ScrollOutput(-1)),
            KeyCode::Down => Some(Message::ScrollOutput(1)),
            KeyCode::PageUp => Some(Message::ScrollOutput(-10)),
            KeyCode::PageDown => Some(Message::ScrollOutput(10)),
            KeyCode::Home => Some(Message::ScrollOutput(-9999)),
            KeyCode::End => Some(Message::ScrollOutput(9999)),
            KeyCode::Char('c') | KeyCode::Char('C') => Some(Message::CopyToClipboard),
            KeyCode::Char('s') | KeyCode::Char('S') => {
                let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
                let extension = match model.session.config.output_format {
                    code2prompt_core::template::OutputFormat::Markdown => "md",
                    code2prompt_core::template::OutputFormat::Json => "json",
                    code2prompt_core::template::OutputFormat::Xml => "xml",
                };
                let filename = format!("prompt_{}.{}", timestamp, extension);
                Some(Message::SaveToFile(filename))
            }
            KeyCode::Enter => Some(Message::RunAnalysis),
            _ => None,
        }
    }

    /// Handle a message using the Elm/Redux pattern.
    /// This uses the pure Model::update() function and executes any side effects.
    fn handle_message(&mut self, message: Message) -> Result<()> {
        let tree_changed = matches!(
            message,
            Message::RefreshFileTree
                | Message::ToggleFileSelection(_)
                | Message::ExpandDirectory(_)
        );
        let (new_model, cmd) = self.model.update(message);
        let selection_changed =
            new_model.session.config.deselected != self.model.session.config.deselected;
        self.model = new_model;

        // Execute any side effects
        self.execute_cmd(cmd)?;
        if tree_changed || selection_changed {
            self.model
                .statistics
                .refresh_counts(&mut self.model.session, &self.model.file_tree_nodes);
        }

        Ok(())
    }

    /// Execute a command (side effect) from the Model::update() function.
    /// This is where all the impure operations happen.
    fn execute_cmd(&mut self, cmd: Cmd) -> Result<()> {
        match cmd {
            Cmd::None => {
                // No side effect
            }

            Cmd::RefreshFileTree => {
                // Always use session-based tree building for proper pattern initialization
                match build_file_tree_from_session(&mut self.model.session) {
                    Ok(tree) => {
                        self.model.file_tree_nodes = tree;
                        self.model.status_message =
                            "File tree loaded with patterns applied and files auto-expanded"
                                .to_string();
                    }
                    Err(e) => {
                        self.model.status_message = format!("Error loading files: {}", e);
                    }
                }
            }

            Cmd::RunAnalysis {
                template_content,
                user_variables,
            } => {
                // Use the current session state (with all user selections)
                let mut session = self.model.session.clone();
                let tx = self.message_tx.clone();

                tokio::spawn(async move {
                    // An empty template delegates to the core's format-specific default.
                    session.config.template_str = template_content;
                    session.config.template_name = if session.config.template_str.is_empty() {
                        "default".to_string()
                    } else {
                        "Custom Template".to_string()
                    };

                    // Transfer user variables from TUI to session config
                    session.config.user_variables = user_variables;

                    match session.generate_prompt() {
                        Ok(rendered) => {
                            let result = AnalysisResults::new(&session, rendered);
                            let _ = tx.send(Message::AnalysisComplete(result));
                        }
                        Err(e) => {
                            let _ = tx.send(Message::AnalysisError(e.to_string()));
                        }
                    }
                });
            }

            Cmd::CopyToClipboard(content) => match copy_to_clipboard(&content) {
                Ok(_) => {
                    self.model.status_message = "Copied to clipboard!".to_string();
                }
                Err(e) => {
                    self.model.status_message = format!("Copy failed: {}", e);
                }
            },

            Cmd::SaveToFile { filename, content } => {
                match save_to_file(std::path::Path::new(&filename), &content) {
                    Ok(_) => {
                        self.model.status_message = format!("Saved to {}", filename);
                    }
                    Err(e) => {
                        self.model.status_message = format!("Save failed: {}", e);
                    }
                }
            }

            Cmd::SaveTemplate { filename, content } => {
                match save_template_to_custom_dir(std::path::Path::new(&filename), &content) {
                    Ok(_) => {
                        self.model.status_message = format!("Template saved as {}", filename);
                        // Refresh templates to show the new one
                        self.model.template.picker.refresh();
                    }
                    Err(e) => {
                        self.model.status_message = format!("Template save failed: {}", e);
                    }
                }
            }
        }

        Ok(())
    }

    fn render_tab_bar_static(model: &Model, frame: &mut Frame, area: Rect) {
        let tabs = vec![
            "1. Selection",
            "2. Settings",
            "3. Statistics",
            "4. Template",
            "5. Output",
        ];
        let selected = match model.current_tab {
            Tab::FileTree => 0,
            Tab::Settings => 1,
            Tab::Statistics => 2,
            Tab::Template => 3,
            Tab::PromptOutput => 4,
        };

        let tabs_widget = Tabs::new(tabs)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Code2Prompt TUI"),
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

    fn render_status_bar_static(model: &Model, frame: &mut Frame, area: Rect) {
        let status_text = if !model.status_message.is_empty() {
            model.status_message.clone()
        } else {
            "Tab/Shift+Tab: Switch tabs | 1/2/3/4: Direct tab | Enter: Run Analysis | Esc/Ctrl+Q: Quit".to_string()
        };

        let status_widget = Paragraph::new(status_text)
            .block(Block::default().borders(Borders::ALL))
            .style(Style::default().fg(Color::Cyan));
        frame.render_widget(status_widget, area);
    }

    /// Convert crossterm KeyEvent to ratatui KeyEvent
    fn convert_crossterm_key(&self, key: crossterm::event::KeyEvent) -> KeyEvent {
        use ratatui::crossterm::event::{KeyCode, KeyEventKind, KeyEventState, KeyModifiers};

        KeyEvent {
            code: match key.code {
                crossterm::event::KeyCode::Backspace => KeyCode::Backspace,
                crossterm::event::KeyCode::Enter => KeyCode::Enter,
                crossterm::event::KeyCode::Left => KeyCode::Left,
                crossterm::event::KeyCode::Right => KeyCode::Right,
                crossterm::event::KeyCode::Up => KeyCode::Up,
                crossterm::event::KeyCode::Down => KeyCode::Down,
                crossterm::event::KeyCode::Home => KeyCode::Home,
                crossterm::event::KeyCode::End => KeyCode::End,
                crossterm::event::KeyCode::PageUp => KeyCode::PageUp,
                crossterm::event::KeyCode::PageDown => KeyCode::PageDown,
                crossterm::event::KeyCode::Tab => KeyCode::Tab,
                crossterm::event::KeyCode::BackTab => KeyCode::BackTab,
                crossterm::event::KeyCode::Delete => KeyCode::Delete,
                crossterm::event::KeyCode::Insert => KeyCode::Insert,
                crossterm::event::KeyCode::F(n) => KeyCode::F(n),
                crossterm::event::KeyCode::Char(c) => KeyCode::Char(c),
                crossterm::event::KeyCode::Null => KeyCode::Null,
                crossterm::event::KeyCode::Esc => KeyCode::Esc,
                _ => KeyCode::Null, // Simplified for other key codes
            },
            modifiers: KeyModifiers::from_bits_truncate(key.modifiers.bits()),
            kind: match key.kind {
                crossterm::event::KeyEventKind::Press => KeyEventKind::Press,
                crossterm::event::KeyEventKind::Repeat => KeyEventKind::Repeat,
                crossterm::event::KeyEventKind::Release => KeyEventKind::Release,
            },
            state: KeyEventState::from_bits_truncate(key.state.bits()),
        }
    }

    /// Try to coalesce two messages if they are similar (e.g., scroll events)
    fn try_coalesce_messages(&self, last_message: &mut Message, new_message: &Message) -> bool {
        match (last_message, new_message) {
            (Message::MoveTreeCursor(delta1), Message::MoveTreeCursor(delta2)) => {
                *delta1 += delta2;
                true
            }
            (Message::MoveSettingsCursor(delta1), Message::MoveSettingsCursor(delta2)) => {
                *delta1 += delta2;
                true
            }
            (Message::ScrollStatistics(delta1), Message::ScrollStatistics(delta2)) => {
                *delta1 += delta2;
                true
            }
            (Message::ScrollOutput(delta1), Message::ScrollOutput(delta2)) => {
                *delta1 += delta2;
                true
            }
            (Message::TemplatePickerMove(delta1), Message::TemplatePickerMove(delta2)) => {
                *delta1 += delta2;
                true
            }
            _ => false, // Cannot coalesce these messages
        }
    }
}

/// Run the Terminal User Interface.
///
/// This is the main entry point for the TUI mode. It parses command-line arguments,
/// initializes the TUI application, and runs the main event loop until the user exits.
///
/// # Returns
///
/// * `Result<()>` - Ok on successful exit, Err if initialization or runtime errors occur
///
/// # Errors
///
/// Returns an error if the TUI cannot be initialized or if runtime errors occur during execution.
pub async fn run_tui(session: Code2PromptSession) -> Result<()> {
    let mut app = TuiApp::new(session)?;

    let result = app.run().await;

    // Clean up terminal
    restore_terminal()?;

    result
}

fn init_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    Terminal::new(backend).map_err(Into::into)
}

fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    fn model_on(tab: Tab) -> Model {
        Model {
            current_tab: tab,
            ..Model::default()
        }
    }

    fn template_model(focus: TemplateFocus, mode: FocusMode) -> Model {
        let mut model = model_on(Tab::Template);
        model.template.set_focus(focus);
        model.template.set_focus_mode(mode);
        model
    }

    /// `Message` has no `PartialEq`, so compare the debug form.
    fn message_for(model: &Model, key: KeyEvent) -> Option<String> {
        TuiApp::handle_key_event(model, key).map(|message| format!("{message:?}"))
    }

    #[rstest]
    #[case::tree_down(Tab::FileTree, key(KeyCode::Char('j')), KeyCode::Down)]
    #[case::tree_up(Tab::FileTree, key(KeyCode::Char('k')), KeyCode::Up)]
    #[case::tree_collapse(Tab::FileTree, key(KeyCode::Char('h')), KeyCode::Left)]
    #[case::tree_expand(Tab::FileTree, key(KeyCode::Char('l')), KeyCode::Right)]
    #[case::tree_top(Tab::FileTree, key(KeyCode::Char('g')), KeyCode::Home)]
    #[case::tree_bottom(
        Tab::FileTree,
        KeyEvent::new(KeyCode::Char('G'), KeyModifiers::SHIFT),
        KeyCode::End
    )]
    #[case::tree_page_down(Tab::FileTree, ctrl('d'), KeyCode::PageDown)]
    #[case::tree_page_up(Tab::FileTree, ctrl('u'), KeyCode::PageUp)]
    #[case::settings_down(Tab::Settings, key(KeyCode::Char('j')), KeyCode::Down)]
    #[case::settings_up(Tab::Settings, key(KeyCode::Char('k')), KeyCode::Up)]
    #[case::settings_cycle_left(Tab::Settings, key(KeyCode::Char('h')), KeyCode::Left)]
    #[case::settings_cycle_right(Tab::Settings, key(KeyCode::Char('l')), KeyCode::Right)]
    #[case::statistics_down(Tab::Statistics, key(KeyCode::Char('j')), KeyCode::Down)]
    #[case::statistics_up(Tab::Statistics, key(KeyCode::Char('k')), KeyCode::Up)]
    #[case::statistics_previous_view(Tab::Statistics, key(KeyCode::Char('h')), KeyCode::Left)]
    #[case::statistics_next_view(Tab::Statistics, key(KeyCode::Char('l')), KeyCode::Right)]
    #[case::statistics_top(Tab::Statistics, key(KeyCode::Char('g')), KeyCode::Home)]
    #[case::statistics_bottom(Tab::Statistics, key(KeyCode::Char('G')), KeyCode::End)]
    #[case::statistics_page_down(Tab::Statistics, ctrl('d'), KeyCode::PageDown)]
    #[case::statistics_page_up(Tab::Statistics, ctrl('u'), KeyCode::PageUp)]
    #[case::output_down(Tab::PromptOutput, key(KeyCode::Char('j')), KeyCode::Down)]
    #[case::output_up(Tab::PromptOutput, key(KeyCode::Char('k')), KeyCode::Up)]
    #[case::output_top(Tab::PromptOutput, key(KeyCode::Char('g')), KeyCode::Home)]
    #[case::output_bottom(Tab::PromptOutput, key(KeyCode::Char('G')), KeyCode::End)]
    #[case::output_page_down(Tab::PromptOutput, ctrl('d'), KeyCode::PageDown)]
    #[case::output_page_up(Tab::PromptOutput, ctrl('u'), KeyCode::PageUp)]
    fn vim_key_acts_like_its_arrow_key(
        #[case] tab: Tab,
        #[case] vim_key: KeyEvent,
        #[case] arrow: KeyCode,
    ) {
        let model = model_on(tab);
        let expected = message_for(&model, key(arrow));

        assert!(expected.is_some(), "{arrow:?} does nothing on {tab:?}");
        assert_eq!(message_for(&model, vim_key), expected);
    }

    #[rstest]
    #[case::down('j', KeyCode::Down)]
    #[case::up('k', KeyCode::Up)]
    fn vim_key_moves_in_the_template_picker(#[case] c: char, #[case] arrow: KeyCode) {
        let model = template_model(TemplateFocus::Picker, FocusMode::Normal);
        let expected = message_for(&model, key(arrow));

        assert!(expected.is_some());
        assert_eq!(message_for(&model, key(KeyCode::Char(c))), expected);
    }

    #[rstest]
    #[case::down('j', KeyCode::Down)]
    #[case::up('k', KeyCode::Up)]
    fn vim_key_moves_in_the_variable_list(#[case] c: char, #[case] arrow: KeyCode) {
        let model = template_model(TemplateFocus::Variables, FocusMode::EditingVariable);
        let expected = message_for(&model, key(arrow));

        assert!(expected.is_some());
        assert_eq!(message_for(&model, key(KeyCode::Char(c))), expected);
    }

    #[test]
    fn l_still_loads_the_selected_template() {
        let model = template_model(TemplateFocus::Picker, FocusMode::Normal);

        assert!(matches!(
            TuiApp::handle_key_event(&model, key(KeyCode::Char('l'))),
            Some(Message::LoadTemplate)
        ));
    }

    #[rstest]
    #[case('j')]
    #[case('k')]
    #[case('h')]
    #[case('l')]
    #[case('g')]
    #[case('G')]
    fn vim_letters_are_typed_in_search_mode(#[case] c: char) {
        let model = Model {
            file_tree_input_mode: FileTreeInputMode::Search,
            search_query: "a".to_string(),
            ..model_on(Tab::FileTree)
        };

        match TuiApp::handle_key_event(&model, key(KeyCode::Char(c))) {
            Some(Message::UpdateSearchQuery(query)) => assert_eq!(query, format!("a{c}")),
            other => panic!("expected the letter to be typed, got {other:?}"),
        }
    }

    #[rstest]
    #[case('j')]
    #[case('k')]
    #[case('g')]
    fn vim_letters_are_typed_in_the_variable_value_editor(#[case] c: char) {
        let mut model = template_model(TemplateFocus::Variables, FocusMode::EditingVariable);
        model.template.variables.editing_variable = Some("name".to_string());
        model.template.variables.show_variable_input = true;

        assert!(matches!(
            TuiApp::handle_key_event(&model, key(KeyCode::Char(c))),
            Some(Message::VariableInputChar(typed)) if typed == c
        ));
    }

    #[test]
    fn vim_letters_are_sent_to_the_template_editor() {
        let model = template_model(TemplateFocus::Editor, FocusMode::EditingTemplate);
        let j = key(KeyCode::Char('j'));

        assert!(matches!(
            TuiApp::handle_key_event(&model, j),
            Some(Message::TemplateEditorInput(sent)) if sent == j
        ));
    }

    #[rstest]
    #[case::ctrl_j(ctrl('j'))]
    #[case::alt_j(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::ALT))]
    #[case::plain_d(key(KeyCode::Char('d')))]
    #[case::alt_ctrl_d(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL | KeyModifiers::ALT))]
    fn other_key_combinations_are_not_navigation(#[case] pressed: KeyEvent) {
        let model = model_on(Tab::FileTree);

        assert!(TuiApp::handle_key_event(&model, pressed).is_none());
    }
}
