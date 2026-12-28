use code2prompt::{
    model::{Cmd, FileTreeInputMode, Message, Model, StatisticsView, Tab},
    render,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    style::{Color, Modifier},
};

fn screen(model: &Model, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| render(model, frame)).unwrap();
    terminal.backend().buffer().clone()
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

fn check_tabs(m: &Model, expected: &[&str], selected: usize) {
    let buf = screen(m, 100, 26);
    let titles = row(&buf, 3);
    for (i, label) in expected.iter().enumerate() {
        let x = titles
            .find(label)
            .unwrap_or_else(|| panic!("missing {label} in {titles}")) as u16;
        assert_eq!(buf[(x, 3)].fg, Color::Red);
        assert_eq!(buf[(x + 1, 3)].fg, Color::White);
        assert!(buf[(x, 3)].modifier.contains(Modifier::BOLD));
        assert_eq!(
            buf[(x, 3)].modifier.contains(Modifier::UNDERLINED),
            i == selected
        );
    }
}

#[test]
fn navigation_redraws_shortcuts_and_preserves_scroll_keys() {
    let mut m = Model::default();
    m.apply(Message::SwitchTab(Tab::Components));
    m.apply(m.page_shortcut('s').unwrap());
    check_tabs(&m, &["Components", "Settings", "Template"], 1);
    m.apply(Message::SwitchTab(Tab::Statistics));
    m.apply(m.page_shortcut('T').unwrap());
    check_tabs(
        &m,
        &["Overview", "Components", "Token Map", "Extensions"],
        2,
    );
    m.apply(Message::ScrollStatistics(5));
    m.apply(m.cycle_page(1).unwrap());
    assert_eq!(m.statistics.scroll, 0);
    check_tabs(
        &m,
        &["Overview", "Components", "Token Map", "Extensions"],
        3,
    );
}

#[test]
fn file_search_reserves_typed_letters() {
    let mut m = Model::default();
    #[cfg(feature = "entity-map")]
    check_tabs(&m, &["Files", "Imports", "Calls"], 0);
    m.apply(Message::EnterSearchMode);
    assert_eq!(m.file_tree_input_mode, FileTreeInputMode::Search);
    let buf = screen(&m, 88, 24);
    assert!((0..88).all(|x| buf[(x, 3)].fg != Color::Red));
    assert!(m.page_shortcut('c').is_none());
}

#[test]
fn settings_scroll_to_the_last_row_without_rebuilding_the_tree() {
    use code2prompt::model::DisplayFileNode;
    let mut m = Model::default();
    m.apply(Message::SwitchTab(Tab::Settings));
    m.file_tree_nodes = vec![DisplayFileNode::new("file.md".into(), 0); 1000];
    let tree = m.file_tree_nodes.as_ptr();
    let items = m.settings.get_settings_items(&m.session);
    for (i, item) in items.iter().enumerate() {
        assert_eq!(m.settings.settings_cursor, i);
        let buf = screen(&m, 80, 16);
        assert!(
            (0..16).any(|y| row(&buf, y).contains(&item.name) && buf[(3, y)].bg == Color::Blue),
            "{}",
            item.name
        );
        assert!(matches!(m.apply(Message::MoveSettingsCursor(1)), Cmd::None));
        assert_eq!(tree, m.file_tree_nodes.as_ptr());
    }
    assert_eq!(m.settings.settings_cursor, items.len() - 1);
}

#[test]
fn resizing_each_view_to_a_tiny_terminal_and_back() {
    let mut m = Model::default();
    for &tab in Tab::SELECTION
        .iter()
        .chain(Tab::COMPOSITION)
        .chain(&[Tab::PromptOutput, Tab::Statistics])
    {
        m.apply(Message::SwitchTab(tab));
        for view in StatisticsView::ALL {
            if tab == Tab::Statistics {
                m.apply(Message::ShowStatisticsView(view));
            }
            for (width, height) in [(1, 1), (28, 8), (80, 24), (120, 40)] {
                let buf = screen(&m, width, height);
                if width >= 80 {
                    assert!(row(&buf, 1).contains("Selection"));
                }
            }
            if tab != Tab::Statistics {
                break;
            }
        }
    }
}
