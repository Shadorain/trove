use std::path::Path;
use crate::config_file::{TroveConfig, load_config};
use crate::models::{Project, Session, Focus};
use crate::data::list_projects;
use crate::provider::Provider;
use crate::multiplexer::Multiplexer;

#[derive(Clone, Debug, PartialEq)]
pub enum SortMode {
    Activity,
    Name,
    Provider,
}

pub struct App {
    pub projects: Vec<Project>,
    pub project_index: usize,       // index into visible_projects()
    pub session_index: usize,
    pub focus: Focus,
    pub message: Option<String>,
    pub confirm: Option<(String, String)>,
    pub input: Option<String>,
    pub active_provider: Option<Provider>,
    pub filter: Option<String>,
    pub filter_mode: bool,
    pub sort: SortMode,
    pub multiplexer: Multiplexer,
    pub config: TroveConfig,
}

impl App {
    pub fn new() -> Self {
        let config = load_config();
        let sort = match config.ui.sort.as_str() {
            "name"     => SortMode::Name,
            "provider" => SortMode::Provider,
            _          => SortMode::Activity,
        };
        let multiplexer = Multiplexer::from_config(&config.multiplexer.kind, config.multiplexer.layout.clone());
        let mut app = Self {
            projects: Vec::new(),
            project_index: 0,
            session_index: 0,
            focus: Focus::Projects,
            message: None,
            confirm: None,
            input: None,
            active_provider: None,
            filter: None,
            filter_mode: false,
            sort,
            multiplexer,
            config,
        };
        app.refresh_projects();
        app
    }

    pub fn refresh_projects(&mut self) {
        let names = list_projects();
        self.projects = names.into_iter().map(Project::load).collect();
        self.apply_sort();
        let visible_len = self.visible_projects().len();
        if visible_len > 0 && self.project_index >= visible_len {
            self.project_index = visible_len - 1;
        }
    }

    fn apply_sort(&mut self) {
        match self.sort {
            SortMode::Activity => {
                self.projects.sort_by(|a, b| b.mtime.cmp(&a.mtime));
            }
            SortMode::Name => {
                self.projects.sort_by(|a, b| a.name.cmp(&b.name));
            }
            SortMode::Provider => {
                self.projects.sort_by(|a, b| {
                    provider_sort_key(a).cmp(&provider_sort_key(b))
                        .then_with(|| a.name.cmp(&b.name))
                });
            }
        }
    }

    pub fn cycle_sort(&mut self) {
        self.sort = match self.sort {
            SortMode::Activity => SortMode::Name,
            SortMode::Name     => SortMode::Provider,
            SortMode::Provider => SortMode::Activity,
        };
        self.apply_sort();
        self.project_index = 0;
        self.session_index = 0;
    }

    /// Projects filtered by current filter string (case-insensitive substring).
    pub fn visible_projects(&self) -> Vec<&Project> {
        match &self.filter {
            Some(f) if !f.is_empty() => {
                let fl = f.to_lowercase();
                self.projects.iter().filter(|p| p.name.to_lowercase().contains(&fl)).collect()
            }
            _ => self.projects.iter().collect(),
        }
    }

    pub fn current_project(&self) -> Option<&Project> {
        self.visible_projects().get(self.project_index).copied()
    }

    pub fn current_session(&self) -> Option<&Session> {
        self.current_project()?.sessions.get(self.session_index)
    }

    pub fn next(&mut self) {
        match self.focus {
            Focus::Projects => {
                let len = self.visible_projects().len();
                if len > 0 {
                    self.project_index = (self.project_index + 1) % len;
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
                let len = self.visible_projects().len();
                if len > 0 {
                    if self.project_index == 0 {
                        self.project_index = len - 1;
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

    pub fn jump_top(&mut self) {
        match self.focus {
            Focus::Projects => { self.project_index = 0; self.session_index = 0; }
            Focus::Sessions => { self.session_index = 0; }
        }
    }

    pub fn jump_bottom(&mut self) {
        match self.focus {
            Focus::Projects => {
                let len = self.visible_projects().len();
                if len > 0 { self.project_index = len - 1; }
                self.session_index = 0;
            }
            Focus::Sessions => {
                if let Some(p) = self.current_project() {
                    let len = p.sessions.len();
                    if len > 0 { self.session_index = len - 1; }
                }
            }
        }
    }

    /// Cycle active provider through enabled providers (Shift-TAB).
    /// None = "All" (show all, default to Claude for new sessions).
    pub fn cycle_provider(&mut self) {
        let enabled = &self.config.providers.enabled;
        let providers: Vec<Provider> = [Provider::Claude, Provider::Gemini, Provider::Codex]
            .into_iter()
            .filter(|p| enabled.contains(&p.name().to_string()))
            .collect();

        self.active_provider = match &self.active_provider {
            None => providers.first().cloned(),
            Some(current) => {
                providers.iter().position(|p| p == current)
                    .and_then(|i| providers.get(i + 1))
                    .cloned()
                // falls back to None when past last provider
            }
        };
    }

    pub fn active_provider_label(&self) -> &str {
        match &self.active_provider {
            None => "All",
            Some(p) => match p {
                Provider::Claude => "Claude",
                Provider::Gemini => "Gemini",
                Provider::Codex  => "Codex",
            },
        }
    }

    pub fn open_in_multiplexer(&mut self, where_to: &str) -> anyhow::Result<()> {
        let (name, path, session_info) = {
            let p = match self.current_project() { Some(p) => p, None => return Ok(()) };
            let sid = if self.focus == Focus::Sessions {
                self.current_session().map(|s| (s.id.clone(), s.provider.clone()))
            } else {
                p.sessions.first().map(|s| (s.id.clone(), s.provider.clone()))
            };
            (p.name.clone(), p.path.clone(), sid)
        };

        let run_cmd: Vec<String> = if let Some((sid, prov)) = session_info {
            prov.resume_argv(&sid)
        } else {
            let prov = self.active_provider.clone().unwrap_or(Provider::Claude);
            vec![prov.new_cmd().to_string()]
        };

        if let Some(msg) = self.multiplexer.open(&name, Path::new(&path), where_to, &run_cmd)? {
            self.message = Some(msg);
        }
        Ok(())
    }
}

fn provider_sort_key(p: &Project) -> u8 {
    let mut counts = [0u32; 3];
    for s in &p.sessions {
        match s.provider {
            Provider::Claude => counts[0] += 1,
            Provider::Gemini => counts[1] += 1,
            Provider::Codex  => counts[2] += 1,
        }
    }
    counts.iter().enumerate()
        .max_by_key(|&(_, c)| c)
        .map(|(i, &c)| if c == 0 { 3 } else { i as u8 })
        .unwrap_or(3)
}
