use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};
use crate::app::App;
use crate::config_file::SortMode;
use crate::models::Focus;
use crate::provider::Provider;
use crate::data::time_ago;

// ── 256-color palette (matching the Python reference UI) ─────────────────────
const PINK:     Color = Color::Rgb(255, 135, 175);  // accent / ◆
const LAVENDER: Color = Color::Rgb(175, 175, 255);  // headings
const SKY:      Color = Color::Rgb(135, 215, 255);  // cyan / filter
const SAGE:     Color = Color::Rgb(175, 215, 135);  // clean git / Gemini
const PEACH:    Color = Color::Rgb(255, 215, 135);  // dirty git / keys / Codex
const ROSE:     Color = Color::Rgb(215, 135, 175);  // latest session dot
const GREY:     Color = Color::Rgb(138, 138, 138);  // dim text / hint labels
const SUB:      Color = Color::Rgb(88,  88,  88 );  // dividers / subdued
const LIGHT:    Color = Color::Rgb(208, 208, 208);  // normal text
const SEL_BG:   Color = Color::Rgb(58,  58,  88 );  // selection background
const WARN:     Color = Color::Rgb(255, 135, 135);  // delete / warn

fn provider_color(p: &Provider) -> Color {
    match p { Provider::Claude => SKY, Provider::Gemini => SAGE, Provider::Codex => PEACH }
}

fn trunc(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max { s.to_owned() }
    else if max <= 1 { chars[..max].iter().collect() }
    else { format!("{}…", chars[..max - 1].iter().collect::<String>()) }
}

// ── Entry point ───────────────────────────────────────────────────────────────

pub fn render(f: &mut Frame, app: &mut App) {
    let full = f.size();
    if full.width < 12 || full.height < 7 { return; }

    let m = 1u16; // outer margin
    let inner = Rect { x: m, y: m, width: full.width.saturating_sub(m * 2), height: full.height.saturating_sub(m * 2) };

    let title_y   = inner.y;
    let div_top_y = inner.y + 1;
    let div_bot_y = inner.y + inner.height.saturating_sub(2);
    let hints_y   = inner.y + inner.height.saturating_sub(1);
    let body_top  = inner.y + 2;
    let body_bot  = div_bot_y;
    let body_h    = body_bot.saturating_sub(body_top);

    // ── Title ─────────────────────────────────────────────────────────────────
    render_title(f, inner.x, title_y, inner.width, app);

    // ── Horizontal dividers ───────────────────────────────────────────────────
    let div = Span::styled("─".repeat(inner.width as usize), Style::default().fg(SUB));
    f.render_widget(Paragraph::new(Line::from(vec![div.clone()])), Rect { x: inner.x, y: div_top_y, width: inner.width, height: 1 });
    f.render_widget(Paragraph::new(Line::from(vec![div])),         Rect { x: inner.x, y: div_bot_y, width: inner.width, height: 1 });

    // ── Body ──────────────────────────────────────────────────────────────────
    if body_h > 0 {
        let max_name = app.visible_projects().iter().map(|p| p.name.len()).max().unwrap_or(8);
        let lw = ((max_name + 8).max(18).min(28)) as u16;
        let gap = 3u16;
        let rx = inner.x + lw + gap;
        let rw = inner.width.saturating_sub(lw + gap);
        let left_area  = Rect { x: inner.x, y: body_top, width: lw,  height: body_h };
        let right_area = Rect { x: rx,       y: body_top, width: rw,  height: body_h };
        render_project_list(f, app, left_area);
        if rw > 0 { render_detail(f, app, right_area); }
    }

    // ── Footer hints ──────────────────────────────────────────────────────────
    render_hints(f, inner.x, hints_y, inner.width, app);

    // ── Overlays ──────────────────────────────────────────────────────────────
    render_overlays(f, full, app);
}

// ── Title bar ─────────────────────────────────────────────────────────────────

fn render_title(f: &mut Frame, x: u16, y: u16, w: u16, app: &App) {
    let vc = app.visible_projects().len();
    let tc = app.projects.len();

    let mut spans = vec![
        Span::styled("◆ ", Style::default().fg(PINK).add_modifier(Modifier::BOLD)),
        Span::styled("trove", Style::default().fg(LAVENDER).add_modifier(Modifier::BOLD)),
    ];

    let count = if app.filter.as_deref().map_or(false, |f| !f.is_empty()) {
        format!("  {}/{}", vc, tc)
    } else {
        format!("  {}", tc)
    };
    spans.push(Span::styled(count, Style::default().fg(GREY)));

    match app.sort {
        SortMode::Activity => {}
        SortMode::Name     => spans.push(Span::styled(" [name]",     Style::default().fg(SUB))),
        SortMode::Provider => spans.push(Span::styled(" [provider]", Style::default().fg(SUB))),
    }

    spans.push(Span::styled(
        format!(" [{}]", app.active_provider_label()),
        Style::default().fg(provider_color(&app.active_provider)).add_modifier(Modifier::BOLD),
    ));

    match (app.filter.as_deref(), app.filter_mode) {
        (Some(f), _) if !f.is_empty() => {
            spans.push(Span::styled(format!(" /{}", f), Style::default().fg(SKY).add_modifier(Modifier::BOLD)));
            if app.filter_mode { spans.push(Span::styled("▌", Style::default().fg(SKY))); }
        }
        (_, true) => {
            spans.push(Span::styled(" /", Style::default().fg(SKY).add_modifier(Modifier::BOLD)));
            spans.push(Span::styled("▌", Style::default().fg(SKY)));
        }
        _ => {}
    }

    f.render_widget(Paragraph::new(Line::from(spans)), Rect { x, y, width: w, height: 1 });
}

// ── Project list (left panel) ─────────────────────────────────────────────────

fn render_project_list(f: &mut Frame, app: &App, area: Rect) {
    let visible = app.visible_projects();
    let h = area.height as usize;

    if visible.is_empty() {
        put(f, area.x + 2, area.y + 1, area.width.saturating_sub(2),
            Line::from(Span::styled("No projects yet.", Style::default().fg(GREY))));
        put(f, area.x + 2, area.y + 2, area.width.saturating_sub(2),
            Line::from(Span::styled("Press p to create one.", Style::default().fg(GREY))));
        return;
    }

    let scroll = app.project_index.saturating_sub(h.saturating_sub(1));

    for (i, p) in visible.iter().enumerate().skip(scroll).take(h) {
        let ry = area.y + (i - scroll) as u16;
        let is_cur   = i == app.project_index;
        let is_focus = is_cur && app.focus == Focus::Projects;
        let bg = if is_focus { SEL_BG } else { Color::Reset };

        let arrow_col = if is_cur { LIGHT } else { GREY };
        let name_col  = if is_cur { LIGHT } else { GREY };
        let mod_flag  = if is_cur { Modifier::BOLD } else { Modifier::empty() };

        let max_nm = area.width.saturating_sub(6) as usize;
        let mut spans = vec![
            Span::styled(if is_cur { "▸ " } else { "  " },
                Style::default().fg(arrow_col).add_modifier(mod_flag)),
            Span::styled(trunc(&p.name, max_nm),
                Style::default().fg(name_col).add_modifier(mod_flag)),
        ];
        if p.dirty {
            spans.push(Span::styled(" ●", Style::default().fg(PEACH)));
        }
        if !p.sessions.is_empty() {
            let cnt_col = if is_focus { GREY } else { SUB };
            spans.push(Span::styled(format!(" [{}]", p.sessions.len()), Style::default().fg(cnt_col)));
        }

        f.render_widget(
            Paragraph::new(Line::from(spans)).style(Style::default().bg(bg)),
            Rect { x: area.x, y: ry, width: area.width, height: 1 },
        );
    }
}

// ── Detail panel (right panel, manual row layout) ─────────────────────────────

fn render_detail(f: &mut Frame, app: &App, area: Rect) {
    let Some(p) = app.current_project() else { return };

    let x   = area.x;
    let w   = area.width;
    let bot = area.y + area.height;
    let mut row = area.y;

    // project name
    put(f, x, row, w, Line::from(Span::styled(&p.name, Style::default().fg(PINK).add_modifier(Modifier::BOLD))));
    row += 1;

    // underline
    let ul = trunc(&"─".repeat(p.name.len()), w.saturating_sub(1) as usize);
    put(f, x, row, w, Line::from(Span::styled(ul, Style::default().fg(SUB))));
    row += 2; // underline + 1 blank

    // git status
    if row < bot {
        let mut spans = vec![];
        if let Some(ref branch) = p.branch {
            let gc  = if p.dirty { PEACH } else { SAGE };
            let sym = if p.dirty { "● " } else { "✓ " };
            let st  = if p.dirty { "dirty" } else { "clean" };
            spans.push(Span::styled(format!("{}{}", sym, branch), Style::default().fg(gc)));
            spans.push(Span::styled(" · ", Style::default().fg(SUB)));
            spans.push(Span::styled(st, Style::default().fg(gc)));
        } else {
            spans.push(Span::styled("no git", Style::default().fg(GREY)));
        }
        spans.push(Span::styled(" · ", Style::default().fg(SUB)));
        spans.push(Span::styled(time_ago(p.mtime), Style::default().fg(GREY)));
        put(f, x, row, w, Line::from(spans));
    }
    row += 2; // status + 1 blank

    // notes
    if !p.notes.is_empty() && row < bot {
        put(f, x, row, w, Line::from(Span::styled("Notes", Style::default().fg(LAVENDER).add_modifier(Modifier::BOLD))));
        row += 1;
        for line in p.notes.lines().take(3) {
            if row >= bot { break; }
            put(f, x, row, w, Line::from(Span::styled(trunc(line, (w.saturating_sub(1)) as usize), Style::default().fg(LIGHT))));
            row += 1;
        }
        row += 1; // blank after notes
    }

    // sessions heading
    if row < bot {
        let label = if p.sessions.is_empty() { "Sessions".to_string() } else { format!("Sessions  {}", p.sessions.len()) };
        put(f, x, row, w, Line::from(Span::styled(label, Style::default().fg(LAVENDER).add_modifier(Modifier::BOLD))));
    }
    row += 2; // heading + 1 blank

    // empty state
    if p.sessions.is_empty() {
        if row < bot {
            put(f, x + 2, row, w.saturating_sub(2),
                Line::from(Span::styled("no sessions yet", Style::default().fg(GREY))));
        }
        return;
    }

    // session rows
    let avail = bot.saturating_sub(row) as usize;
    let scroll = app.session_index.saturating_sub(avail.saturating_sub(1));

    for (i, s) in p.sessions.iter().enumerate().skip(scroll).take(avail) {
        if row >= bot { break; }
        let is_sel    = i == app.session_index && app.focus == Focus::Sessions;
        let is_latest = i == 0;

        let ts       = s.mtime.format("%m-%d %H:%M").to_string();
        let dot      = if is_latest { "● " } else { "· " };
        let dot_col  = if is_latest { ROSE } else { SUB };
        let titl_col = if is_latest { LIGHT } else { GREY };
        let prov_col = provider_color(&s.provider);

        // title truncation: prefix = dot(2) + badge(3) + sp(1) + ts(11) + 2sp = 19 chars
        let prefix_w = 2 + 3 + 1 + ts.len() + 2;
        let title_w  = (w as usize).saturating_sub(prefix_w + 1);
        let title_txt = if s.title.is_empty() {
            format!("session {}", &s.id[..s.id.len().min(8)])
        } else {
            trunc(&s.title, title_w)
        };

        let bg = if is_sel { SEL_BG } else { Color::Reset };
        let t_mod = if is_sel { Modifier::BOLD } else { Modifier::empty() };

        let spans = vec![
            Span::styled(dot, Style::default().fg(dot_col).add_modifier(Modifier::BOLD)),
            Span::styled(format!("[{}]", s.provider.label()), Style::default().fg(prov_col).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
            Span::styled(ts, Style::default().fg(GREY)),
            Span::raw("  "),
            Span::styled(title_txt, Style::default().fg(titl_col).add_modifier(t_mod)),
        ];
        f.render_widget(
            Paragraph::new(Line::from(spans)).style(Style::default().bg(bg)),
            Rect { x, y: row, width: w, height: 1 },
        );
        row += 1;
    }
}

// ── Footer hints ──────────────────────────────────────────────────────────────

fn render_hints(f: &mut Frame, x: u16, y: u16, w: u16, app: &App) {
    let session_can_manage = app.focus == Focus::Sessions
        && app.current_session().map_or(false, |s| s.provider.can_manage_sessions());

    let items: &[(&str, &str)] = if app.filter_mode {
        &[("type", "filter"), ("↵", "confirm"), ("ESC", "clear")]
    } else if app.focus == Focus::Sessions && session_can_manage {
        &[("j/k", "navigate"), ("↵/r", "resume"), ("t/v/s", "split"), ("d", "delete"), ("a", "archive"), ("q/ESC", "back")]
    } else if app.focus == Focus::Sessions {
        &[("j/k", "navigate"), ("↵/r", "resume"), ("t/v/s", "split"), ("q/ESC", "back")]
    } else {
        &[
            ("j/k/l/h", "navigate"),
            ("↵/r", "open"),
            ("p", "new project"),
            ("n", "new session"),
            ("N", "notes"),
            ("/", "filter"),
            ("o", "sort"),
            ("⇥", "provider"),
            ("d/a", "del/arch"),
            ("q", "quit"),
        ]
    };

    let mut spans: Vec<Span> = Vec::new();
    let mut used = 0usize;
    for (i, (key, label)) in items.iter().enumerate() {
        let piece_w = key.len() + 1 + label.len() + if i > 0 { 2 } else { 0 };
        if used + piece_w >= w as usize { break; }
        if i > 0 { spans.push(Span::raw("  ")); used += 2; }
        spans.push(Span::styled(*key,   Style::default().fg(PEACH).add_modifier(Modifier::BOLD)));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(*label, Style::default().fg(GREY)));
        used += key.len() + 1 + label.len();
    }

    f.render_widget(Paragraph::new(Line::from(spans)), Rect { x, y, width: w, height: 1 });
}

// ── Overlays (message, confirm, input) ───────────────────────────────────────

fn render_overlays(f: &mut Frame, full: Rect, app: &App) {
    // Status message (bottom-center)
    if let Some(ref msg) = app.message {
        let mw = (msg.len() as u16 + 4).min(full.width.saturating_sub(4));
        let area = Rect {
            x: full.x + (full.width.saturating_sub(mw)) / 2,
            y: full.y + full.height.saturating_sub(3),
            width: mw, height: 1,
        };
        f.render_widget(
            Paragraph::new(Span::styled(trunc(msg, mw.saturating_sub(4) as usize),
                Style::default().fg(LIGHT).add_modifier(Modifier::BOLD))).style(Style::default().bg(SEL_BG)),
            area,
        );
    }

    // Confirm dialog (rounded, red)
    if let Some((ref action, ref name)) = app.confirm {
        let content = format!("  {}   {}   y / n  ", action.to_uppercase(), name);
        let bw = (content.len() as u16 + 2).min(full.width.saturating_sub(4));
        let bx = full.x + (full.width.saturating_sub(bw)) / 2;
        let by = full.y + full.height.saturating_sub(5) / 2;
        let warn_style = Style::default().fg(WARN);
        f.render_widget(
            Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)
                .border_style(warn_style)
                .title(Span::styled(format!(" {} ", action), warn_style.add_modifier(Modifier::BOLD))),
            Rect { x: bx, y: by, width: bw, height: 3 },
        );
        f.render_widget(
            Paragraph::new(Span::styled(trunc(&content, bw.saturating_sub(2) as usize),
                warn_style.add_modifier(Modifier::BOLD))),
            Rect { x: bx + 1, y: by + 1, width: bw.saturating_sub(2), height: 1 },
        );
    }

    // New project input (rounded, lavender)
    if let Some(ref name) = app.input {
        let prompt = "  new project: ";
        let bw = 60u16.min(full.width.saturating_sub(4));
        let bx = full.x + (full.width.saturating_sub(bw)) / 2;
        let by = full.y + full.height.saturating_sub(5) / 2;
        let bdr_style = Style::default().fg(LAVENDER);
        f.render_widget(
            Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)
                .border_style(bdr_style)
                .title(Span::styled(" New Project ", bdr_style.add_modifier(Modifier::BOLD))),
            Rect { x: bx, y: by, width: bw, height: 3 },
        );
        let inner_w = bw.saturating_sub(2) as usize;
        let display = format!("{}{}", prompt, name);
        f.render_widget(
            Paragraph::new(Span::styled(trunc(&display, inner_w), Style::default().fg(LIGHT).add_modifier(Modifier::BOLD))),
            Rect { x: bx + 1, y: by + 1, width: bw.saturating_sub(2), height: 1 },
        );
    }
}

// ── Utility: render a single Line at an absolute position ────────────────────

fn put(f: &mut Frame, x: u16, y: u16, w: u16, line: Line) {
    if w == 0 { return; }
    f.render_widget(Paragraph::new(line), Rect { x, y, width: w, height: 1 });
}
