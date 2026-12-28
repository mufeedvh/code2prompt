use crate::model::{Component, Model};
use ratatui::{prelude::*, widgets::*};

pub fn render(model: &Model, frame: &mut Frame, area: Rect) {
    let [main, controls] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(area);
    let [list, details] = if area.width >= 70 {
        Layout::horizontal([Constraint::Length(29), Constraint::Min(0)]).areas(main)
    } else {
        Layout::vertical([Constraint::Length(9), Constraint::Min(0)]).areas(main)
    };
    let c = &model.composition;
    let cfg = &model.session.config;
    let generated = model.template.uses_automatic_template;
    let mode = if generated { "Generated" } else { "Custom" };
    let items = Component::ALL.iter().map(|&item| {
        let on = match item {
            Component::Mode => return ListItem::new(format!("Mode   {mode}")).fg(Color::Yellow),
            Component::Tree | Component::Files if !generated => {
                return ListItem::new(format!(" ·  {}", item.label())).dark_gray();
            }
            Component::Tree => c.tree,
            Component::Files => c.files,
            Component::Git => cfg.diff_enabled,
            #[cfg(feature = "entity-map")]
            Component::Entities => cfg.entity_map,
            #[cfg(feature = "entity-map")]
            Component::Imports => c.graphs[0].enabled,
            #[cfg(feature = "entity-map")]
            Component::Calls => c.graphs[1].enabled,
        };
        ListItem::new(format!("[{}] {}", if on { "x" } else { " " }, item.label())).fg(if on {
            Color::Green
        } else {
            Color::Gray
        })
    });
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::bordered().title(" Components "))
            .highlight_symbol("› ")
            .highlight_style(Style::new().bg(Color::Blue).white().bold()),
        list,
        &mut ListState::default().with_selected(Some(c.cursor)),
    );
    let description = match c.current() {
        Component::Mode => {
            "Generated builds Handlebars from your choices. Custom keeps an independent draft. Open Template to edit, load or save prompts."
        }
        Component::Tree => {
            "Show paths for selected files. Enable Full Directory Tree in Settings for the entire tree."
        }
        Component::Files => {
            "Include the selected file contents. Change line numbers, code fences and format in Settings."
        }
        Component::Git => {
            "Include working tree changes. Git data is independent of file selection."
        }
        #[cfg(feature = "entity-map")]
        Component::Entities => {
            "Include names, signatures and line ranges for selected files. Custom variable: {{code_map}}."
        }
        #[cfg(feature = "entity-map")]
        Component::Imports => "Dependencies between files. Custom variable: {{{import_graph}}}.",
        #[cfg(feature = "entity-map")]
        Component::Calls => "Direct calls between functions. Custom variable: {{{call_graph}}}.",
    };
    let mut lines = vec![
        Line::styled(c.current().label(), Style::new().cyan().bold()),
        Line::raw(""),
        Line::raw(description),
        Line::raw(""),
    ];
    #[cfg(feature = "entity-map")]
    if let Some(kind) = model.graph_kind() {
        let opts = &c.graphs[kind];
        let focus = model.explorer.browsers[kind].focus.and_then(|i| {
            model
                .explorer
                .snapshot
                .as_ref()
                .map(|s| s.nodes[kind][i].label.as_str())
        });
        lines.extend([
            Line::raw(format!(
                "Entry   {}",
                focus.unwrap_or("Choose in Selection")
            )),
            Line::raw(format!(
                "o Scope {:?}    f Format {}",
                opts.scope,
                opts.format()
            )),
            Line::raw(format!(
                "d {:?}   w {}   +/- Depth {}   b Limit {}",
                opts.direction,
                if opts.dfs { "DFS" } else { "BFS" },
                opts.depth,
                opts.limit
            )),
            Line::raw("Depth, direction and limit apply to Focus only.").dark_gray(),
            Line::raw("e Save graph    y Copy graph").yellow(),
        ]);
    }
    if !generated {
        lines.push(Line::raw("Custom mode uses your template for tree and file layout.").yellow());
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(format!(" {mode} · {:?} ", cfg.output_format))),
        details,
    );
    frame.render_widget(
        Paragraph::new(
            "↑↓ Navigate   Space Toggle   m Mode   Enter Generate\n[ ] Switch view   Tab Next step",
        )
        .gray(),
        controls,
    );
}

pub fn breakdown(model: &Model, frame: &mut Frame, area: Rect) {
    let mut lines = vec![];
    if let Some(result) = &model.prompt_output.result {
        lines.push(
            Line::raw(format!(
                "Output   {} tokens · {} bytes · {}",
                result.token_count,
                result.prompt.len(),
                result.model_info
            ))
            .cyan()
            .bold(),
        );
        lines.push(
            Line::raw(
                "Section counts are estimates. Formatting and token boundaries affect totals.",
            )
            .gray(),
        );
        lines.push(Line::raw(""));
        for (name, tokens) in &model.statistics.components {
            let width = area.width.saturating_sub(36) as usize;
            let bars = tokens.saturating_mul(width) / result.token_count.max(1);
            lines.push(Line::from(vec![
                Span::raw(format!("{name:<20} {tokens:>9}  ")),
                Span::raw("━".repeat(bars.min(width))).green(),
            ]));
        }
    } else {
        lines.push(Line::raw("Press Enter to generate a prompt."));
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" Last generated prompt ")),
        area,
    );
}
