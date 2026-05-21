use std::path::PathBuf;
use std::env;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use serde::{Deserialize, Serialize};

// ── Constants ─────────────────────────────────────────────────────────────────
pub const TITLE_LEN: usize = 80;
pub const MAX_TITLE_LINES: usize = 200;

lazy_static::lazy_static! {
    pub static ref HOME: PathBuf = PathBuf::from(env::var("HOME").expect("HOME environment variable not set"));
    pub static ref PROJ_DIR: PathBuf = PathBuf::from(env::var("TROVE_PROJECTS_DIR").unwrap_or_else(|_| HOME.join("projects").to_string_lossy().into_owned()));
    pub static ref ARCHIVE_DIR: PathBuf = PROJ_DIR.join(".archive");
    // Claude Code sessions
    pub static ref CLAUDE_SESS: PathBuf = HOME.join(".claude").join("projects");
    // Gemini CLI sessions
    pub static ref GEMINI_TMP: PathBuf = HOME.join(".gemini").join("tmp");
    pub static ref GEMINI_PROJ_MAP: PathBuf = HOME.join(".gemini").join("projects.json");
    // Codex CLI sessions
    pub static ref CODEX_SESS: PathBuf = HOME.join(".codex").join("sessions");
    pub static ref ZELLIJ_LAYOUT_ENV: String = env::var("TROVE_ZELLIJ_LAYOUT").unwrap_or_default();
    pub static ref TITLE_CACHE: PathBuf = HOME.join(".cache").join("trove").join("titles.json");
    pub static ref GLOBAL_TITLE_CACHE: Mutex<TitleCache> = Mutex::new(TitleCache::new());
    pub static ref CACHE_DIRTY: AtomicBool = AtomicBool::new(false);
}

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct TitleCacheEntry {
    pub mtime: u64,
    pub title: String,
}

pub type TitleCache = std::collections::HashMap<String, TitleCacheEntry>;
