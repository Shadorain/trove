use chrono::{DateTime, Local};
use std::path::PathBuf;
use crate::config::*;
use crate::data::*;

#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub branch: Option<String>,
    pub dirty: bool,
    pub mtime: Option<DateTime<Local>>,
    pub notes: String,
    pub sessions: Vec<Session>,
}

impl Project {
    pub fn load(name: String) -> Self {
        let path = PROJ_DIR.join(&name);
        let (branch, dirty) = git_info(&path);
        let mtime = last_modified(&path);
        let notes = read_notes(&path);
        let sessions = find_sessions(&path)
            .into_iter()
            .map(|(mtime, id, title, path)| Session { mtime, id, title, _path: path })
            .collect();
        
        Project {
            name,
            path,
            branch,
            dirty,
            mtime,
            notes,
            sessions,
        }
    }

    pub fn resume_cmd(&self) -> String {
        resume_cmd_for(&self.path)
    }
}

#[derive(Debug, Clone)]
pub struct Session {
    pub mtime: DateTime<Local>,
    pub id: String,
    pub title: String,
    pub _path: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Focus {
    Projects,
    Sessions,
}
