pub mod config;
pub mod models;
pub mod data;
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

// ── CLI & Main ────────────────────────────────────────────────────────────────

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
                if key.kind == KeyEventKind::Press {
                    if let Some(ref mut name) = app.input {
                        match key.code {
                            KeyCode::Enter => {
                                let name = name.trim().to_string();
                                if !name.is_empty() {
                                    let path = PROJ_DIR.join(&name);
                                    fs::create_dir_all(path.join(".claude"))?;
                                    app.message = Some(format!("Created {}", name));
                                    app.refresh_projects();
                                    if let Some(pos) = app.projects.iter().position(|p| p.name == name) {
                                        app.project_index = pos;
                                    }
                                }
                                app.input = None;
                            }
                            KeyCode::Esc => {
                                app.input = None;
                            }
                            KeyCode::Backspace => {
                                name.pop();
                            }
                            KeyCode::Char(c) => {
                                name.push(c);
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if let Some((action, name)) = app.confirm.take() {
                        if key.code == KeyCode::Char('y') || key.code == KeyCode::Char('Y') {
                            let path = PROJ_DIR.join(&name);
                            match action.as_str() {
                                "delete" => {
                                    fs::remove_dir_all(path)?;
                                    app.message = Some(format!("Deleted {}", name));
                                }
                                "archive" => {
                                    if !ARCHIVE_DIR.exists() {
                                        fs::create_dir_all(&*ARCHIVE_DIR)?;
                                    }
                                    fs::rename(&path, ARCHIVE_DIR.join(&name))?;
                                    app.message = Some(format!("Archived {}", name));
                                }
                                _ => {}
                            }
                            app.refresh_projects();
                        } else {
                            app.message = None;
                        }
                        continue;
                    }

                    app.message = None;

                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            if app.focus == Focus::Sessions {
                                app.focus = Focus::Projects;
                            } else {
                                break;
                            }
                        }
                        KeyCode::Char('j') | KeyCode::Down => app.next(),
                        KeyCode::Char('k') | KeyCode::Up => app.previous(),
                        KeyCode::Char('l') | KeyCode::Right => app.right(),
                        KeyCode::Char('h') | KeyCode::Left => app.left(),
                        KeyCode::Enter | KeyCode::Char('r') => {
                            if let Some(p) = app.current_project() {
                                let cmd = if app.focus == Focus::Sessions {
                                    if let Some(s) = app.current_session() {
                                        format!("cd '{}' && claude --resume '{}'", p.path.display(), s.id)
                                    } else {
                                        resume_cmd_for(&p.path)
                                    }
                                } else {
                                    format!("cd '{}' && {}", p.path.display(), resume_cmd_for(&p.path))
                                };
                                if let Some(ref path) = action_file {
                                    fs::write(path, cmd)?;
                                } else {
                                    println!("{}", cmd);
                                }
                                break;
                            }
                        }
                        KeyCode::Char('t') => { app.open_in_zellij("tab")?; }
                        KeyCode::Char('v') => { app.open_in_zellij("right")?; }
                        KeyCode::Char('s') => { app.open_in_zellij("down")?; }
                        KeyCode::Char('p') => {
                            app.input = Some(String::new());
                        }
                        KeyCode::Char('n') => {
                            if let Some(p) = app.current_project() {
                                let cmd = format!("cd '{}' && claude", p.path.display());
                                if let Some(ref path) = action_file {
                                    fs::write(path, cmd)?;
                                } else {
                                    println!("{}", cmd);
                                }
                                break;
                            }
                        }
                        KeyCode::Char('N') => {
                            if let Some(p) = app.current_project() {
                                let notes_file = p.path.join(".claude").join("notes.md");
                                fs::create_dir_all(notes_file.parent().unwrap())?;
                                let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
                                
                                disable_raw_mode()?;
                                execute!(io::stdout(), LeaveAlternateScreen)?;
                                
                                std::process::Command::new(editor).arg(notes_file).status()?;
                                
                                enable_raw_mode()?;
                                execute!(io::stdout(), EnterAlternateScreen)?;
                                terminal.clear()?;
                                app.refresh_projects();
                            }
                        }
                        KeyCode::Char('d') => {
                            if let Some(p) = app.current_project() {
                                app.confirm = Some(("delete".to_string(), p.name.clone()));
                            }
                        }
                        KeyCode::Char('a') => {
                            if let Some(p) = app.current_project() {
                                app.confirm = Some(("archive".to_string(), p.name.clone()));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    save_title_cache().ok();
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::try_parse();
    
    let (command, action_file) = match args {
        Ok(a) => (a.command, Some(a.action_file)),
        Err(_) => (None, None), // Fallback for no args or just trove
    };

    match command {
        Some(Commands::Ls) => {
            for p in list_projects() {
                println!("{}", p);
            }
        }
        Some(Commands::New { name }) => {
            let path = PROJ_DIR.join(name);
            fs::create_dir_all(path.join(".claude"))?;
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
        None => {
            run_tui(action_file)?;
        }
    }

    Ok(())
}
