use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};
use crate::app::{App, SortMode};
use crate::models::Focus;
use crate::provider::Provider;
use crate::data::time_ago;

fn provider_color(p: &Provider) -> Color {
    match p {
        Provider::Claude => Color::Blue,
        Provider::Gemini => Color::Green,
        Provider::Codex  => Color::Yellow,
    }
}

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(f.size());

    // ── Title bar ─────────────────────────────────────────────────────────────
    let visible_count = app.visible_projects().len();
    let total_count   = app.projects.len();
    let count_str = if app.filter.as_deref().map_or(false, |f| !f.is_empty()) {
        format!("  {}/{} projects", visible_count, total_count)
    } else {
        format!("  {} projects", total_count)
    };

    let sort_label = match app.sort {
        SortMode::Activity => "",
        SortMode::Name     => " [name]",
        SortMode::Provider => " [provider]",
    };

    let provider_label = if app.active_provider.is_some() {
        format!(" [{}]", app.active_provider_label())
    } else {
        String::new()
    };

    let filter_display = match &app.filter {
        Some(f) if !f.is_empty() => format!(" /{}", f),
        _ => String::new(),
    };

    let mut title_spans = vec![
        Span::styled("◆ ", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
        Span::styled("trove", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled(count_str, Style::default().fg(Color::DarkGray)),
    ];
    if !sort_label.is_empty() {
        title_spans.push(Span::styled(sort_label, Style::default().fg(Color::DarkGray)));
    }
    if !provider_label.is_empty() {
        let color = app.active_provider.as_ref().map(provider_color).unwrap_or(Color::DarkGray);
        title_spans.push(Span::styled(provider_label, Style::default().fg(color).add_modifier(Modifier::BOLD)));
    }
    if !filter_display.is_empty() {
        let filter_style = if app.filter_mode {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Cyan)
        };
        title_spans.push(Span::styled(filter_display, filter_style));
        if app.filter_mode {
            title_spans.push(Span::styled("▌", Style::default().fg(Color::Cyan).add_modifier(Modifier::RAPID_BLINK)));
        }
    } else if app.filter_mode {
        title_spans.push(Span::styled(" /", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)));
        title_spans.push(Span::styled("▌", Style::default().fg(Color::Cyan)));
    }

    let title = Paragraph::new(Line::from(title_spans))
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(title, chunks[0]);

    // ── Body ──────────────────────────────────────────────────────────────────
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(chunks[1]);

    // Projects list
    let visible = app.visible_projects();
    let projects_items: Vec<ListItem> = visible
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let is_selected = i == app.project_index && app.focus == Focus::Projects;
            let style = if is_selected {
                Style::default().bg(Color::Rgb(60, 60, 60)).add_modifier(Modifier::BOLD)
            } else if i == app.project_index {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            let mut spans = vec![
                Span::styled(if i == app.project_index { "▸ " } else { "  " }, style),
                Span::styled(&p.name, style),
            ];
            if p.dirty {
                spans.push(Span::styled(" ●", Style::default().fg(Color::Yellow)));
            }
            let sess_count = p.sessions.len();
            if sess_count > 0 {
                spans.push(Span::styled(
                    format!(" [{}]", sess_count),
                    Style::default().fg(if is_selected { Color::White } else { Color::DarkGray }),
                ));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();

    let projects_list = List::new(projects_items)
        .block(Block::default().borders(Borders::RIGHT).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(projects_list, body_chunks[0]);

    // Project details
    if let Some(p) = app.current_project() {
        let details_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(5),
                Constraint::Min(0),
            ])
            .split(body_chunks[1]);

        f.render_widget(
            Paragraph::new(Span::styled(&p.name, Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))),
            details_chunks[0],
        );
        f.render_widget(
            Paragraph::new(Span::styled("─".repeat(p.name.len()), Style::default().fg(Color::DarkGray))),
            details_chunks[1],
        );

        let mut status_spans = vec![];
        if let Some(ref branch) = p.branch {
            let color = if p.dirty { Color::Yellow } else { Color::Green };
            let symbol = if p.dirty { "● " } else { "✓ " };
            status_spans.push(Span::styled(format!("{}{}", symbol, branch), Style::default().fg(color)));
            status_spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
            status_spans.push(Span::styled(if p.dirty { "dirty" } else { "clean" }, Style::default().fg(color)));
        } else {
            status_spans.push(Span::styled("no git", Style::default().fg(Color::DarkGray)));
        }
        status_spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        status_spans.push(Span::styled(time_ago(p.mtime), Style::default().fg(Color::DarkGray)));
        f.render_widget(Paragraph::new(Line::from(status_spans)), details_chunks[2]);

        if !p.notes.is_empty() {
            f.render_widget(
                Paragraph::new(format!("Notes\n{}", p.notes)).wrap(Wrap { trim: true }),
                details_chunks[3],
            );
        }

        let sessions_label = format!("Sessions  {}", p.sessions.len());
        let sessions_block = Block::default()
            .title(Span::styled(sessions_label, Style::default().add_modifier(Modifier::BOLD)));

        let sessions_items: Vec<ListItem> = p.sessions.iter().enumerate().map(|(i, s)| {
            let is_selected = i == app.session_index && app.focus == Focus::Sessions;
            let bg_style = if is_selected { Style::default().bg(Color::Rgb(60, 60, 60)) } else { Style::default() };

            let ts = s.mtime.format("%m-%d %H:%M").to_string();
            let dot = if i == 0 { "● " } else { "· " };
            let dot_color = if i == 0 { Color::Magenta } else { Color::DarkGray };

            let prov_color = provider_color(&s.provider);
            let spans = vec![
                Span::styled(dot, Style::default().fg(dot_color).add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!("[{}]", s.provider.label()),
                    Style::default().fg(prov_color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(" ", Style::default()),
                Span::styled(ts, Style::default().fg(Color::DarkGray)),
                Span::styled("  ", Style::default()),
                Span::styled(
                    &s.title,
                    if is_selected { Style::default().add_modifier(Modifier::BOLD) } else { Style::default() },
                ),
            ];
            ListItem::new(Line::from(spans)).style(bg_style)
        }).collect();

        f.render_widget(List::new(sessions_items).block(sessions_block), details_chunks[4]);
    }

    // ── Footer hints ──────────────────────────────────────────────────────────
    let hints = if app.filter_mode {
        "type to filter  ↵ confirm  ESC clear"
    } else if app.focus == Focus::Sessions {
        "j/k navigate  ↵/r resume  t tab  v/s split  q/ESC back"
    } else {
        "j/k/l/h  ↵ open  t/v/s split  p new  n session  N notes  / filter  o sort  ⇥ provider  d/a del/arch  q quit"
    };
    f.render_widget(
        Paragraph::new(Span::styled(hints, Style::default().fg(Color::DarkGray))),
        chunks[2],
    );

    // ── Overlays ──────────────────────────────────────────────────────────────

    if let Some(ref msg) = app.message {
        let msg_len = msg.len() as u16 + 4;
        let area = Rect {
            x: (f.size().width.saturating_sub(msg_len)) / 2,
            y: f.size().height.saturating_sub(3),
            width: msg_len,
            height: 1,
        };
        f.render_widget(
            Paragraph::new(Span::styled(msg, Style::default().bg(Color::Rgb(60, 60, 60)).add_modifier(Modifier::BOLD))),
            area,
        );
    }

    if let Some((ref action, ref name)) = app.confirm {
        let line = format!(" {}   {}   y / n ", action.to_uppercase(), name);
        let box_w = (line.len() + 4) as u16;
        let area = Rect {
            x: (f.size().width.saturating_sub(box_w)) / 2,
            y: (f.size().height.saturating_sub(3)) / 2,
            width: box_w,
            height: 3,
        };
        f.render_widget(
            Block::default().borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Red))
                .title(Span::styled(action, Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
            area,
        );
        f.render_widget(
            Paragraph::new(Span::styled(line, Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
            Rect { x: area.x + 1, y: area.y + 1, width: area.width - 2, height: 1 },
        );
    }

    if let Some(ref name) = app.input {
        let prompt = "  new project: ";
        let line = format!("{}{}", prompt, name);
        let box_w = 60u16.min(f.size().width.saturating_sub(4));
        let area = Rect {
            x: (f.size().width.saturating_sub(box_w)) / 2,
            y: (f.size().height.saturating_sub(3)) / 2,
            width: box_w,
            height: 3,
        };
        f.render_widget(
            Block::default().borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title("New Project"),
            area,
        );
        f.render_widget(
            Paragraph::new(Span::styled(line, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
            Rect { x: area.x + 1, y: area.y + 1, width: area.width - 2, height: 1 },
        );
    }
}
