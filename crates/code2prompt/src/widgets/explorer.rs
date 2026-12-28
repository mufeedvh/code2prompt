use crate::model::Model;
use ratatui::{prelude::*, widgets::*};

pub fn render(model: &Model, frame: &mut Frame, area: Rect) {
    let kind = model.graph_kind().unwrap();
    let browser = &model.explorer.browsers[kind];
    let Some(snapshot) = &model.explorer.snapshot else {
        frame.render_widget(
            Paragraph::new(
                model
                    .explorer
                    .error
                    .as_deref()
                    .unwrap_or("Indexing project…"),
            )
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(" Graph · r Reload ")),
            area,
        );
        return;
    };
    let nodes = &snapshot.nodes[kind];
    let [header, body, info, controls] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(2),
        Constraint::Length(2),
    ])
    .areas(area);
    let mut session = model.session.clone();
    let mut column = |frame: &mut Frame, rect: Rect, title: &str, ids: &[usize], active: bool| {
        let height = rect.height.saturating_sub(2) as usize;
        let cursor = if active { browser.cursor } else { 0 };
        let start = cursor
            .saturating_sub(height / 2)
            .min(ids.len().saturating_sub(height));
        let mut rows = Vec::new();
        for (j, &i) in ids.iter().enumerate().skip(start).take(height) {
            let node = &nodes[i];
            let selected = session.is_file_selected(node.path.as_ref());
            let path = if let Some(line) = node.line
                && browser.search.is_some()
            {
                format!("   {}:{line}", node.path)
            } else {
                String::new()
            };
            let style = if active && j == cursor {
                Style::new().bg(Color::Blue).white().bold()
            } else if selected {
                Style::new().green()
            } else {
                Style::new().gray()
            };
            rows.push(
                ListItem::new(format!(
                    "{} {}{path}",
                    if selected { "✓" } else { "·" },
                    node.label
                ))
                .style(style),
            );
        }
        if ids.is_empty() {
            rows.push(ListItem::new("  No matches").dark_gray());
        }
        let block = Block::bordered()
            .title(format!(" {title} · {} ", ids.len()))
            .border_style(if active {
                Style::new().cyan()
            } else {
                Style::new().dark_gray()
            });
        frame.render_widget(List::new(rows).block(block), rect);
    };
    if let Some(query) = &browser.search {
        frame.render_widget(
            Paragraph::new(format!(
                " / {query}{}",
                if browser.typing {
                    "▏"
                } else {
                    "  ·  / Search"
                }
            ))
            .yellow(),
            header,
        );
        column(
            frame,
            body,
            "Search by name or path",
            &browser.matches,
            true,
        );
        frame.render_widget(
            Paragraph::new(if browser.typing {
                "↑↓ Choose   Enter Focus   Esc Cancel"
            } else {
                "↑↓ Choose   Enter Focus   Space Toggle file   x Related view
/ Search   [ ] Switch view   e Save graph   y Copy graph   r Reload"
            })
            .gray(),
            controls,
        );
    } else {
        let titles = if kind == 0 {
            ["Imported by", "File", "Imports"]
        } else {
            ["Callers", "Function", "Callees"]
        };
        let trail = browser
            .history
            .iter()
            .rev()
            .take(3)
            .rev()
            .chain(browser.focus.iter())
            .map(|&i| nodes[i].label.as_str())
            .collect::<Vec<_>>()
            .join(" › ");
        frame.render_widget(Paragraph::new(trail).yellow(), header);
        if area.width < 63 {
            column(
                frame,
                body,
                titles[browser.column],
                &browser.columns[browser.column],
                true,
            );
        } else {
            let cols = Layout::horizontal([Constraint::Ratio(1, 3); 3]).split(body);
            for i in 0..3 {
                column(
                    frame,
                    cols[i],
                    titles[i],
                    &browser.columns[i],
                    i == browser.column,
                );
            }
        }
        frame.render_widget(Paragraph::new("←→ Column  ↑↓ Move  Enter Focus  Space Toggle file  / Search  Backspace Back\nx Related view   e Save graph   y Copy graph   m Format   r Reload").gray(),controls);
    }
    if let Some(i) = browser.current() {
        let n = &nodes[i];
        let position = n.line.map(|l| format!(":{l}")).unwrap_or_default();
        let options = &model.composition.graphs[kind];
        frame.render_widget(
            Paragraph::new(format!(
                " {}{position}\n {} files selected   ·   Export {:?} / {}",
                n.path,
                model.statistics.selected_count,
                options.scope,
                options.format()
            ))
            .cyan(),
            info,
        );
    }
}
