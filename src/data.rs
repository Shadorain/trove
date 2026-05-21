use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use chrono::{DateTime, Local};
use std::sync::atomic::Ordering;
use crate::config::*;
use crate::provider::Provider;

pub fn list_projects() -> Vec<String> {
    if !PROJ_DIR.exists() {
        return Vec::new();
    }
    let mut projects: Vec<String> = PROJ_DIR
        .read_dir()
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.is_dir() && !path.file_name()?.to_string_lossy().starts_with('.') {
                Some(path.file_name()?.to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();
    projects.sort_unstable();
    projects
}

pub fn git_info(path: &Path) -> (Option<String>, bool) {
    let branch = Command::new("git")
        .arg("branch").arg("--show-current")
        .current_dir(path).output().ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let dirty = branch.as_ref().and_then(|_| {
        Command::new("git")
            .arg("status").arg("--porcelain")
            .current_dir(path).output().ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| !s.trim().is_empty())
    }).unwrap_or(false);

    (branch, dirty)
}

pub fn last_modified(path: &Path) -> Option<DateTime<Local>> {
    fs::metadata(path)
        .and_then(|m| m.modified()).ok()
        .map(DateTime::<Local>::from)
}

pub fn read_notes(path: &Path) -> String {
    let trove_notes = path.join(".trove").join("notes.md");
    let claude_notes = path.join(".claude").join("notes.md");
    if trove_notes.exists() {
        fs::read_to_string(trove_notes).unwrap_or_default().trim().to_string()
    } else {
        fs::read_to_string(claude_notes).unwrap_or_default().trim().to_string()
    }
}

pub fn time_ago(dt: Option<DateTime<Local>>) -> String {
    if let Some(dt) = dt {
        let now = Local::now();
        let delta = now.signed_duration_since(dt);
        if delta.num_days() >= 365      { format!("{}y ago", delta.num_days() / 365) }
        else if delta.num_days() >= 30  { format!("{}mo ago", delta.num_days() / 30) }
        else if delta.num_days() >= 1   { format!("{}d ago", delta.num_days()) }
        else if delta.num_hours() >= 1  { format!("{}h ago", delta.num_hours()) }
        else if delta.num_minutes() >= 1 { format!("{}m ago", delta.num_minutes()) }
        else { "just now".to_string() }
    } else {
        "—".to_string()
    }
}

// ── Session discovery ─────────────────────────────────────────────────────────

/// Returns all sessions for a project across all enabled providers, newest first.
pub fn find_sessions(path: &Path) -> Vec<(DateTime<Local>, String, String, PathBuf, Provider)> {
    let mut out = Vec::new();
    out.extend(find_claude_sessions(path));
    out.extend(find_gemini_sessions(path));
    out.extend(find_codex_sessions(path));
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out
}

pub fn find_claude_sessions(path: &Path) -> Vec<(DateTime<Local>, String, String, PathBuf, Provider)> {
    if !CLAUDE_SESS.exists() {
        return Vec::new();
    }
    let encoded_path = path.canonicalize().ok().map(|p| p.to_string_lossy().replace('/', "-"));
    let sdir = match encoded_path {
        Some(ep) => CLAUDE_SESS.join(ep),
        None => return Vec::new(),
    };
    if !sdir.is_dir() { return Vec::new(); }

    let mut out = Vec::new();
    for entry in fs::read_dir(&sdir).into_iter().flatten().flatten() {
        let f = entry.path();
        if f.extension().map_or(false, |ext| ext == "jsonl") {
            if let Ok(meta) = f.metadata() {
                if let Ok(mtime_sys) = meta.modified() {
                    let mtime = DateTime::<Local>::from(mtime_sys);
                    if let Some(sid) = f.file_stem().and_then(|s| s.to_str()).map(|s| s.to_string()) {
                        let title = session_title_for(&f, &Provider::Claude);
                        out.push((mtime, sid, title, f, Provider::Claude));
                    }
                }
            }
        }
    }
    out
}

pub fn find_gemini_sessions(path: &Path) -> Vec<(DateTime<Local>, String, String, PathBuf, Provider)> {
    if !GEMINI_TMP.exists() || !GEMINI_PROJ_MAP.exists() {
        return Vec::new();
    }
    let content = match fs::read_to_string(&*GEMINI_PROJ_MAP) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let map: serde_json::Value = match serde_json::from_str(&content) {
        Ok(m) => m,
        Err(_) => return Vec::new(),
    };
    let canonical = match path.canonicalize() { Ok(p) => p, Err(_) => return Vec::new() };
    let canonical_str = canonical.to_string_lossy();

    // Format is {"projects": {"/path": "name"}} or directly {"/path": "name"}
    let inner = map.get("projects").unwrap_or(&map);
    let project_name = inner.as_object()
        .and_then(|obj| obj.iter().find(|(k, _)| k.as_str() == canonical_str))
        .and_then(|(_, v)| v.as_str())
        .map(|s| s.to_string());

    let project_name = match project_name { Some(n) => n, None => return Vec::new() };

    let chats_dir = GEMINI_TMP.join(&project_name).join("chats");
    if !chats_dir.is_dir() { return Vec::new(); }

    let mut out = Vec::new();
    for entry in fs::read_dir(&chats_dir).into_iter().flatten().flatten() {
        let f = entry.path();
        if f.extension().map_or(false, |ext| ext == "jsonl") {
            if let Ok(meta) = f.metadata() {
                if let Ok(mtime_sys) = meta.modified() {
                    let mtime = DateTime::<Local>::from(mtime_sys);
                    if let Some(sid) = extract_gemini_session_id(&f) {
                        let title = session_title_for(&f, &Provider::Gemini);
                        out.push((mtime, sid, title, f, Provider::Gemini));
                    }
                }
            }
        }
    }
    out
}

pub fn find_codex_sessions(path: &Path) -> Vec<(DateTime<Local>, String, String, PathBuf, Provider)> {
    if !CODEX_SESS.exists() { return Vec::new(); }
    let canonical = match path.canonicalize() { Ok(p) => p, Err(_) => return Vec::new() };
    let canonical_str = canonical.to_string_lossy().to_string();

    let mut all_files = Vec::new();
    collect_jsonl_files(&CODEX_SESS, &mut all_files);

    let mut out = Vec::new();
    for f in all_files {
        if let Ok(meta) = f.metadata() {
            if let Ok(mtime_sys) = meta.modified() {
                let mtime = DateTime::<Local>::from(mtime_sys);
                if let Some((sid, cwd)) = extract_codex_meta(&f) {
                    if cwd == canonical_str {
                        let title = session_title_for(&f, &Provider::Codex);
                        out.push((mtime, sid, title, f, Provider::Codex));
                    }
                }
            }
        }
    }
    out
}

fn collect_jsonl_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_jsonl_files(&p, out);
            } else if p.extension().map_or(false, |ext| ext == "jsonl") {
                out.push(p);
            }
        }
    }
}

fn extract_gemini_session_id(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let reader = std::io::BufReader::new(file);
    for line in std::io::BufRead::lines(reader) {
        let line = line.ok()?;
        if let Ok(d) = serde_json::from_str::<serde_json::Value>(&line) {
            if let Some(id) = d.get("sessionId").and_then(|v| v.as_str()) {
                return Some(id.to_string());
            }
        }
        break;
    }
    None
}

fn extract_codex_meta(path: &Path) -> Option<(String, String)> {
    let file = fs::File::open(path).ok()?;
    let reader = std::io::BufReader::new(file);
    for line in std::io::BufRead::lines(reader) {
        let line = line.ok()?;
        if let Ok(d) = serde_json::from_str::<serde_json::Value>(&line) {
            if d.get("type").and_then(|v| v.as_str()) == Some("session_meta") {
                let payload = d.get("payload")?;
                let id  = payload.get("id").and_then(|v| v.as_str())?.to_string();
                let cwd = payload.get("cwd").and_then(|v| v.as_str())?.to_string();
                return Some((id, cwd));
            }
        }
        break;
    }
    None
}

// ── Title cache / extraction ──────────────────────────────────────────────────

pub fn load_title_cache() -> anyhow::Result<()> {
    let mut cache = GLOBAL_TITLE_CACHE.lock().unwrap();
    if TITLE_CACHE.exists() {
        let content = fs::read_to_string(&*TITLE_CACHE)?;
        *cache = serde_json::from_str(&content)?;
    }
    Ok(())
}

pub fn save_title_cache() -> anyhow::Result<()> {
    if !CACHE_DIRTY.load(Ordering::SeqCst) { return Ok(()); }
    let cache = GLOBAL_TITLE_CACHE.lock().unwrap();
    if let Some(parent) = TITLE_CACHE.parent() {
        if !parent.exists() { fs::create_dir_all(parent)?; }
    }
    fs::write(&*TITLE_CACHE, serde_json::to_string(&*cache)?)?;
    CACHE_DIRTY.store(false, Ordering::SeqCst);
    Ok(())
}

pub fn session_title_for(jsonl_path: &Path, provider: &Provider) -> String {
    let mut cache = GLOBAL_TITLE_CACHE.lock().unwrap();
    let key = jsonl_path.to_string_lossy().to_string();

    let mtime = fs::metadata(jsonl_path)
        .and_then(|m| m.modified()).ok()
        .and_then(|st| st.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());

    if let Some(entry) = cache.get(&key) {
        if Some(entry.mtime) == mtime { return entry.title.clone(); }
    }

    let title = match provider {
        Provider::Claude => extract_title_claude(jsonl_path),
        Provider::Gemini => extract_title_gemini(jsonl_path),
        Provider::Codex  => extract_title_codex(jsonl_path),
    };

    if let Some(mtime_val) = mtime {
        cache.insert(key, TitleCacheEntry { mtime: mtime_val, title: title.clone() });
        CACHE_DIRTY.store(true, Ordering::SeqCst);
    }
    title
}

fn extract_title_claude(jsonl_path: &Path) -> String {
    let mut summary: Option<String> = None;
    let mut first_msg: Option<String> = None;

    if let Ok(file) = fs::File::open(jsonl_path) {
        let reader = std::io::BufReader::new(file);
        for (i, line) in std::io::BufRead::lines(reader).enumerate() {
            if i >= MAX_TITLE_LINES && (summary.is_some() || first_msg.is_some()) { break; }
            if i >= MAX_TITLE_LINES * 4 { break; }
            if let Ok(lc) = line {
                if let Ok(d) = serde_json::from_str::<serde_json::Value>(&lc) {
                    let t = d.get("type").and_then(|v| v.as_str());
                    if t == Some("summary") && summary.is_none() {
                        if let Some(s) = d.get("summary").and_then(|v| v.as_str()) {
                            if !s.trim().is_empty() { summary = Some(s.trim().to_string()); }
                        }
                    } else if t == Some("user") && first_msg.is_none() {
                        if d.get("isMeta").map_or(false, |v| v.as_bool().unwrap_or(false)) { continue; }
                        if let Some(msg) = d.get("message") {
                            let mut text = String::new();
                            if let Some(content) = msg.get("content") {
                                if let Some(s) = content.as_str() {
                                    text = s.to_string();
                                } else if let Some(arr) = content.as_array() {
                                    for item in arr {
                                        if item.get("type") == Some(&serde_json::Value::String("text".into())) {
                                            if let Some(s) = item.get("text").and_then(|v| v.as_str()) {
                                                text = s.to_string(); break;
                                            }
                                        }
                                    }
                                }
                            }
                            text = text.trim().to_string();
                            if text.is_empty() { continue; }
                            let skips = ["<command-name>", "<command-message>", "<command-args>",
                                "<local-command", "<system-reminder>", "<bash-stdout>",
                                "<bash-stderr>", "<bash-input>", "Caveat:", "{}"];
                            if skips.iter().any(|&s| text.starts_with(s)) { continue; }
                            if text.len() < 4 { continue; }
                            first_msg = Some(text.chars().take(TITLE_LEN).collect());
                        }
                    }
                }
            }
        }
    }
    summary.unwrap_or_else(|| first_msg.unwrap_or_default())
}

fn extract_title_gemini(jsonl_path: &Path) -> String {
    if let Ok(file) = fs::File::open(jsonl_path) {
        let reader = std::io::BufReader::new(file);
        for (i, line) in std::io::BufRead::lines(reader).enumerate() {
            if i == 0 { continue; } // session header
            if i >= MAX_TITLE_LINES * 4 { break; }
            if let Ok(lc) = line {
                if lc.trim_start().starts_with("{\"$set\"") { continue; }
                if let Ok(d) = serde_json::from_str::<serde_json::Value>(&lc) {
                    if d.get("type").and_then(|v| v.as_str()) == Some("info") { continue; }
                    if let Some(text) = d.get("content").and_then(|v| v.as_str()) {
                        let text = text.trim();
                        if text.len() >= 4 && !text.starts_with('<') && !text.starts_with('{') {
                            return text.chars().take(TITLE_LEN).collect();
                        }
                    }
                }
            }
        }
    }
    String::new()
}

fn extract_title_codex(jsonl_path: &Path) -> String {
    if let Ok(file) = fs::File::open(jsonl_path) {
        let reader = std::io::BufReader::new(file);
        for (i, line) in std::io::BufRead::lines(reader).enumerate() {
            if i == 0 { continue; } // session_meta
            if i >= MAX_TITLE_LINES * 4 { break; }
            if let Ok(lc) = line {
                if let Ok(d) = serde_json::from_str::<serde_json::Value>(&lc) {
                    // event_msg with user_message payload is the cleanest source
                    if d.get("type").and_then(|v| v.as_str()) == Some("event_msg") {
                        if let Some(payload) = d.get("payload") {
                            if payload.get("type").and_then(|v| v.as_str()) == Some("user_message") {
                                if let Some(text) = payload.get("message").and_then(|v| v.as_str()) {
                                    let text = text.trim();
                                    if text.len() >= 4 { return text.chars().take(TITLE_LEN).collect(); }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    String::new()
}

// ── Legacy helpers (used by Commands::Open subcommand) ────────────────────────

pub fn latest_session_id(path: &Path) -> Option<String> {
    if !CLAUDE_SESS.exists() { return None; }
    let encoded_path = path.canonicalize().ok()?.to_string_lossy().replace('/', "-");
    let sdir = CLAUDE_SESS.join(encoded_path);
    if !sdir.is_dir() { return None; }

    let mut files: Vec<PathBuf> = fs::read_dir(&sdir).ok()?
        .filter_map(|e| {
            let p = e.ok()?.path();
            p.extension().map_or(false, |ext| ext == "jsonl").then_some(p)
        })
        .collect();
    files.sort_by_key(|f| f.metadata().and_then(|m| m.modified()).ok()
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH));
    files.last().and_then(|f| f.file_stem()?.to_string_lossy().into_owned().into())
}

pub fn resume_cmd_for(path: &Path) -> String {
    if let Some(sid) = latest_session_id(path) {
        format!("claude --resume '{}'", sid)
    } else {
        "claude".to_string()
    }
}
