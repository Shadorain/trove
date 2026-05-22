pub mod config;
pub mod config_file;
pub mod provider;
pub mod models;
pub mod data;
pub mod multiplexer;
pub mod app;
pub mod ui;

use std::fs;
use std::io;
use std::time::Duration;
use anyhow::Result;
use clap::Parser;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::config::*;
use crate::models::Focus;
use crate::app::App;
use crate::data::*;

// ── CLI ───────────────────────────────────────────────────────────────────────

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long)]
    action_file: std::path::PathBuf,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand, Debug)]
enum Commands {
    Ls,
    New { name: String },
    Open { name: String },
}

// ── TUI ───────────────────────────────────────────────────────────────────────

fn run_tui(action_file: Option<std::path::PathBuf>) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    load_title_cache().ok();

    loop {
        terminal.draw(|f| ui::render(f, &mut app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press { continue; }

                // ── Filter input mode ─────────────────────────────────────────
                if app.filter_mode {
                    if let Some(ref mut f) = app.filter {
                        match key.code {
                            KeyCode::Esc => {
                                app.filter = None;
                                app.filter_mode = false;
                                app.project_index = 0;
                            }
                            KeyCode::Enter => { app.filter_mode = false; }
                            KeyCode::Backspace => { f.pop(); app.project_index = 0; }
                            KeyCode::Char(c) => { f.push(c); app.project_index = 0; }
                            _ => {}
                        }
                    }
                    continue;
                }

                // ── New project input mode ────────────────────────────────────
                if let Some(ref mut name) = app.input {
                    match key.code {
                        KeyCode::Enter => {
                            let name = name.trim().to_string();
                            if !name.is_empty() {
                                let path = PROJ_DIR.join(&name);
                                fs::create_dir_all(path.join(".trove"))?;
                                app.message = Some(format!("Created {}", name));
                                app.refresh_projects();
                                if let Some(pos) = app.visible_projects().iter().position(|p| p.name == name) {
                                    app.project_index = pos;
                                }
                            }
                            app.input = None;
                        }
                        KeyCode::Esc      => { app.input = None; }
                        KeyCode::Backspace => { name.pop(); }
                        KeyCode::Char(c)  => { name.push(c); }
                        _ => {}
                    }
                    continue;
                }

                // ── Confirmation dialog ───────────────────────────────────────
                if let Some((action, name)) = app.confirm.take() {
                    if key.code == KeyCode::Char('y') || key.code == KeyCode::Char('Y') {
                        match action.as_str() {
                            "delete" => {
                                let path = PROJ_DIR.join(&name);
                                fs::remove_dir_all(path)?;
                                app.message = Some(format!("Deleted {}", name));
                                app.refresh_projects();
                            }
                            "archive" => {
                                let path = PROJ_DIR.join(&name);
                                if !ARCHIVE_DIR.exists() { fs::create_dir_all(&*ARCHIVE_DIR)?; }
                                fs::rename(&path, ARCHIVE_DIR.join(&name))?;
                                app.message = Some(format!("Archived {}", name));
                                app.refresh_projects();
                            }
                            "delete-session" => {
                                let file = std::path::Path::new(&name);
                                match fs::remove_file(file) {
                                    Ok(_) => app.message = Some("Session deleted.".into()),
                                    Err(e) => app.message = Some(format!("Delete failed: {}", e)),
                                }
                                app.refresh_projects();
                                app.session_index = app.session_index.saturating_sub(1);
                            }
                            "archive-session" => {
                                let file = std::path::Path::new(&name);
                                if let Some(fname) = file.file_name() {
                                    let archive_dir = HOME.join(".trove").join("archived-sessions");
                                    if !archive_dir.exists() { fs::create_dir_all(&archive_dir)?; }
                                    match fs::rename(file, archive_dir.join(fname)) {
                                        Ok(_) => app.message = Some("Session archived.".into()),
                                        Err(e) => app.message = Some(format!("Archive failed: {}", e)),
                                    }
                                }
                                app.refresh_projects();
                                app.session_index = app.session_index.saturating_sub(1);
                            }
                            _ => {}
                        }
                    } else {
                        app.message = None;
                    }
                    continue;
                }

                app.message = None;

                // ── Normal keybindings ────────────────────────────────────────
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        if app.filter.is_some() {
                            app.filter = None;
                            app.filter_mode = false;
                            app.project_index = 0;
                        } else if app.focus == Focus::Sessions {
                            app.focus = Focus::Projects;
                        } else {
                            break;
                        }
                    }

                    // Navigation
                    KeyCode::Char('j') | KeyCode::Down  => app.next(),
                    KeyCode::Char('k') | KeyCode::Up    => app.previous(),
                    KeyCode::Char('l') | KeyCode::Right => app.right(),
                    KeyCode::Char('h') | KeyCode::Left  => app.left(),
                    KeyCode::Char('g') => app.jump_top(),
                    KeyCode::Char('G') => app.jump_bottom(),

                    // Sort cycle
                    KeyCode::Char('o') => app.cycle_sort(),

                    // Provider cycle (Shift-TAB)
                    KeyCode::BackTab => app.cycle_provider(),

                    // Filter
                    KeyCode::Char('/') => {
                        app.filter = Some(String::new());
                        app.filter_mode = true;
                        app.project_index = 0;
                    }

                    // Open / Resume
                    KeyCode::Enter | KeyCode::Char('r') => {
                        if let Some(p) = app.current_project() {
                            let cmd = if app.focus == Focus::Sessions {
                                if let Some(s) = app.current_session() {
                                    format!("cd '{}' && {}", p.path.display(), s.provider.resume_cmd(&s.id))
                                } else {
                                    format!("cd '{}' && {}", p.path.display(), p.resume_cmd())
                                }
                            } else {
                                format!("cd '{}' && {}", p.path.display(), p.resume_cmd())
                            };
                            if let Some(ref path) = action_file {
                                fs::write(path, cmd)?;
                            } else {
                                println!("{}", cmd);
                            }
                            break;
                        }
                    }

                    // Multiplexer open
                    KeyCode::Char('t') => { app.open_in_multiplexer("tab")?; }
                    KeyCode::Char('v') => { app.open_in_multiplexer("right")?; }
                    KeyCode::Char('s') => { app.open_in_multiplexer("down")?; }

                    // New project
                    KeyCode::Char('p') => { app.input = Some(String::new()); }

                    // New session (uses active_provider)
                    KeyCode::Char('n') => {
                        if let Some(p) = app.current_project() {
                            let prov = app.active_provider.clone();
                            let cmd = format!("cd '{}' && {}", p.path.display(), prov.new_cmd());
                            if let Some(ref path) = action_file {
                                fs::write(path, cmd)?;
                            } else {
                                println!("{}", cmd);
                            }
                            break;
                        }
                    }

                    // Edit notes
                    KeyCode::Char('N') => {
                        if let Some(p) = app.current_project() {
                            let notes_dir = p.path.join(".trove");
                            let notes_file = notes_dir.join("notes.md");
                            fs::create_dir_all(&notes_dir)?;
                            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".into());

                            disable_raw_mode()?;
                            execute!(io::stdout(), LeaveAlternateScreen)?;
                            std::process::Command::new(editor).arg(&notes_file).status()?;
                            enable_raw_mode()?;
                            execute!(io::stdout(), EnterAlternateScreen)?;
                            terminal.clear()?;
                            app.refresh_projects();
                        }
                    }

                    // Delete / Archive (project or session depending on focus)
                    KeyCode::Char('d') => {
                        if app.focus == Focus::Sessions {
                            if let Some(s) = app.current_session() {
                                if s.provider.can_manage_sessions() {
                                    app.confirm = Some(("delete-session".into(), s.file.to_string_lossy().into_owned()));
                                }
                            }
                        } else if let Some(p) = app.current_project() {
                            app.confirm = Some(("delete".into(), p.name.clone()));
                        }
                    }
                    KeyCode::Char('a') => {
                        if app.focus == Focus::Sessions {
                            if let Some(s) = app.current_session() {
                                if s.provider.can_manage_sessions() {
                                    app.confirm = Some(("archive-session".into(), s.file.to_string_lossy().into_owned()));
                                }
                            }
                        } else if let Some(p) = app.current_project() {
                            app.confirm = Some(("archive".into(), p.name.clone()));
                        }
                    }

                    _ => {}
                }
            }
        }
    }

    save_title_cache().ok();
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() -> Result<()> {
    let args = Args::try_parse();
    let (command, action_file) = match args {
        Ok(a) => (a.command, Some(a.action_file)),
        Err(_) => (None, None),
    };

    match command {
        Some(Commands::Ls) => {
            for p in list_projects() { println!("{}", p); }
        }
        Some(Commands::New { name }) => {
            let path = PROJ_DIR.join(name);
            fs::create_dir_all(path.join(".trove"))?;
            println!("Created {}", path.display());
        }
        Some(Commands::Open { name }) => {
            let path = PROJ_DIR.join(name);
            if path.is_dir() {
                println!("cd '{}' && {}", path.display(), resume_cmd_for(&path));
            } else {
                anyhow::bail!("No project: {}", path.display());
            }
        }
        None => run_tui(action_file)?,
    }
    Ok(())
}
