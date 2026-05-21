use std::env;
use std::path::Path;
use std::process::Command;
use crate::config::*;
use crate::models::{Project, Session, Focus};
use crate::data::{list_projects, latest_session_id};

pub struct App {
    pub projects: Vec<Project>,
    pub project_index: usize,
    pub session_index: usize,
    pub focus: Focus,
    pub message: Option<String>,
    pub confirm: Option<(String, String)>,
    pub input: Option<String>,
    pub _should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            projects: Vec::new(),
            project_index: 0,
            session_index: 0,
            focus: Focus::Projects,
            message: None,
            confirm: None,
            input: None,
            _should_quit: false,
        };
        app.refresh_projects();
        app
    }

    pub fn refresh_projects(&mut self) {
        let names = list_projects();
        self.projects = names
            .into_iter()
            .map(|name| Project::load(name))
            .collect();
        
        if self.project_index >= self.projects.len() && !self.projects.is_empty() {
            self.project_index = self.projects.len() - 1;
        }
    }

    pub fn current_project(&self) -> Option<&Project> {
        self.projects.get(self.project_index)
    }

    pub fn current_session(&self) -> Option<&Session> {
        self.current_project()?.sessions.get(self.session_index)
    }

    pub fn next(&mut self) {
        match self.focus {
            Focus::Projects => {
                if !self.projects.is_empty() {
                    self.project_index = (self.project_index + 1) % self.projects.len();
                    self.session_index = 0;
                }
            }
            Focus::Sessions => {
                if let Some(p) = self.current_project() {
                    if !p.sessions.is_empty() {
                        self.session_index = (self.session_index + 1) % p.sessions.len();
                    }
                }
            }
        }
    }

    pub fn previous(&mut self) {
        match self.focus {
            Focus::Projects => {
                if !self.projects.is_empty() {
                    if self.project_index == 0 {
                        self.project_index = self.projects.len() - 1;
                    } else {
                        self.project_index -= 1;
                    }
                    self.session_index = 0;
                }
            }
            Focus::Sessions => {
                if let Some(p) = self.current_project() {
                    if !p.sessions.is_empty() {
                        if self.session_index == 0 {
                            self.session_index = p.sessions.len() - 1;
                        } else {
                            self.session_index -= 1;
                        }
                    }
                }
            }
        }
    }

    pub fn right(&mut self) {
        if self.focus == Focus::Projects {
            if let Some(p) = self.current_project() {
                if !p.sessions.is_empty() {
                    self.focus = Focus::Sessions;
                    self.session_index = 0;
                }
            }
        }
    }

    pub fn left(&mut self) {
        if self.focus == Focus::Sessions {
            self.focus = Focus::Projects;
        }
    }

    pub fn open_in_zellij(&mut self, where_to: &str) -> anyhow::Result<()> {
        let p = match self.current_project() {
            Some(p) => p,
            None => return Ok(()),
        };
        
        let session_id = if self.focus == Focus::Sessions {
            self.current_session().map(|s| s.id.clone())
        } else {
            latest_session_id(&p.path)
        };

        if env::var("ZELLIJ").is_err() {
            self.message = Some("Not in Zellij".to_string());
            return Ok(());
        }

        let run_cmd = if let Some(sid) = session_id {
            vec!["claude".to_string(), "--resume".to_string(), sid]
        } else {
            vec!["claude".to_string()]
        };

        let mut cmd = Command::new("zellij");
        cmd.arg("action");
        
        match where_to {
            "tab" => {
                cmd.arg("new-tab").arg("--name").arg(&p.name).arg("--cwd").arg(&p.path);
                if !ZELLIJ_LAYOUT_ENV.is_empty() && Path::new(&*ZELLIJ_LAYOUT_ENV).exists() {
                    cmd.arg("--layout").arg(&*ZELLIJ_LAYOUT_ENV);
                }
                cmd.arg("--").args(run_cmd);
            }
            "right" | "down" => {
                cmd.arg("new-pane").arg("-d").arg(where_to).arg("--cwd").arg(&p.path).arg("--").args(run_cmd);
            }
            _ => return Ok(()),
        }

        cmd.spawn()?.wait()?;
        self.message = Some(format!("Opened in {}", where_to));
        Ok(())
    }
}
