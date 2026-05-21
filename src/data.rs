use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use chrono::{DateTime, Local};
use std::sync::atomic::Ordering;
use crate::config::*;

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
        .arg("branch")
        .arg("--show-current")
        .current_dir(path)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let dirty = branch.as_ref().and_then(|_| {
        Command::new("git")
            .arg("status")
            .arg("--porcelain")
            .current_dir(path)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|s| !s.trim().is_empty())
    }).unwrap_or(false);

    (branch, dirty)
}

pub fn last_modified(path: &Path) -> Option<DateTime<Local>> {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .map(DateTime::<Local>::from)
}

pub fn read_notes(path: &Path) -> String {
    let notes_file = path.join(".claude").join("notes.md");
    fs::read_to_string(notes_file).unwrap_or_default().trim().to_string()
}

pub fn time_ago(dt: Option<DateTime<Local>>) -> String {
    if let Some(dt) = dt {
        let now = Local::now();
        let delta = now.signed_duration_since(dt);

        if delta.num_days() >= 365 {
            format!("{}y ago", delta.num_days() / 365)
        } else if delta.num_days() >= 30 {
            format!("{}mo ago", delta.num_days() / 30)
        } else if delta.num_days() >= 1 {
            format!("{}d ago", delta.num_days())
        } else if delta.num_hours() >= 1 {
            format!("{}h ago", delta.num_hours())
        } else if delta.num_minutes() >= 1 {
            format!("{}m ago", delta.num_minutes())
        } else {
            "just now".to_string()
        }
    } else {
        "—".to_string()
    }
}

pub fn latest_session_id(path: &Path) -> Option<String> {
    if !CLAUDE_SESS.exists() {
        return None;
    }
    let encoded_path = path.canonicalize().ok()?.to_string_lossy().replace('/', "-");
    let sdir = CLAUDE_SESS.join(encoded_path);

    if !sdir.is_dir() {
        return None;
    }

    let mut files: Vec<PathBuf> = fs::read_dir(&sdir)
        .ok()?
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension().map_or(false, |ext| ext == "jsonl") {
                Some(path)
            } else {
                None
            }
        })
        .collect();

    files.sort_by_key(|f| f.metadata().and_then(|m| m.modified()).ok().unwrap_or(std::time::SystemTime::UNIX_EPOCH));
    files.last().and_then(|f| f.file_stem()?.to_string_lossy().into_owned().into())
}

pub fn resume_cmd_for(path: &Path) -> String {
    if let Some(sid) = latest_session_id(path) {
        format!("claude --resume '{}'", sid)
    } else {
        "claude".to_string()
    }
}

pub fn load_title_cache() -> anyhow::Result<()> {
    let mut cache = GLOBAL_TITLE_CACHE.lock().unwrap();
    if TITLE_CACHE.exists() {
        let content = fs::read_to_string(&*TITLE_CACHE)?;
        *cache = serde_json::from_str(&content)?;
    }
    Ok(())
}

pub fn save_title_cache() -> anyhow::Result<()> {
    if !CACHE_DIRTY.load(Ordering::SeqCst) {
        return Ok(());
    }
    let cache = GLOBAL_TITLE_CACHE.lock().unwrap();
    if let Some(parent) = TITLE_CACHE.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)?;
        }
    }
    let content = serde_json::to_string(&*cache)?;
    fs::write(&*TITLE_CACHE, content)?;
    CACHE_DIRTY.store(false, Ordering::SeqCst);
    Ok(())
}

fn extract_title(jsonl_path: &Path) -> String {
    let mut summary: Option<String> = None;
    let mut first_msg: Option<String> = None;

    if let Ok(file) = fs::File::open(jsonl_path) {
        let reader = std::io::BufReader::new(file);
        for (i, line) in std::io::BufRead::lines(reader).enumerate() {
            if i >= MAX_TITLE_LINES && (summary.is_some() || first_msg.is_some()) {
                break;
            }
            if i >= MAX_TITLE_LINES * 4 {
                break;
            }

            if let Ok(line_content) = line {
                if let Ok(d) = serde_json::from_str::<serde_json::Value>(&line_content) {
                    let t = d.get("type").and_then(|v| v.as_str());
                    if t == Some("summary") && summary.is_none() {
                        if let Some(s) = d.get("summary").and_then(|v| v.as_str()) {
                            if !s.trim().is_empty() {
                                summary = Some(s.trim().to_string());
                            }
                        }
                    } else if t == Some("user") && first_msg.is_none() {
                        if d.get("isMeta").map_or(false, |v| v.as_bool().unwrap_or(false)) {
                            continue;
                        }
                        if let Some(msg) = d.get("message") {
                            let mut text = String::new();
                            if let Some(content) = msg.get("content") {
                                if let Some(s) = content.as_str() {
                                    text = s.to_string();
                                } else if let Some(arr) = content.as_array() {
                                    for item in arr {
                                        if item.get("type") == Some(&serde_json::Value::String("text".to_string())) {
                                            if let Some(s) = item.get("text").and_then(|v| v.as_str()) {
                                                text = s.to_string();
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            text = text.trim().to_string();
                            if text.is_empty() {
                                continue;
                            }

                            let skips = [
                                "<command-name>", "<command-message>", "<command-args>",
                                "<local-command", "<system-reminder>",
                                "<bash-stdout>", "<bash-stderr>", "<bash-input>",
                                "Caveat:", "{}",
                            ];
                            if skips.iter().any(|&s| text.starts_with(s)) {
                                continue;
                            }
                            if text.len() < 4 {
                                continue;
                            }
                            first_msg = Some(text.chars().take(TITLE_LEN).collect());
                        }
                    }
                }
            }
        }
    }
    summary.unwrap_or_else(|| first_msg.unwrap_or_default())
}

pub fn session_title(jsonl_path: &Path) -> String {
    let mut cache = GLOBAL_TITLE_CACHE.lock().unwrap();
    let key = jsonl_path.to_string_lossy().to_string();

    let mtime = fs::metadata(jsonl_path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|st| st.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());

    if let Some(cached_entry) = cache.get(&key) {
        if Some(cached_entry.mtime) == mtime {
            return cached_entry.title.clone();
        }
    }

    let title = extract_title(jsonl_path);
    if let Some(mtime_val) = mtime {
        cache.insert(key, TitleCacheEntry { mtime: mtime_val, title: title.clone() });
        CACHE_DIRTY.store(true, Ordering::SeqCst);
    }
    title
}

pub fn find_sessions(path: &Path) -> Vec<(DateTime<Local>, String, String, PathBuf)> {
    if !CLAUDE_SESS.exists() {
        return Vec::new();
    }
    let encoded_path = path.canonicalize().ok().map(|p| p.to_string_lossy().replace('/', "-"));
    let sdir = match encoded_path {
        Some(ep) => CLAUDE_SESS.join(ep),
        None => return Vec::new(),
    };

    if !sdir.is_dir() {
        return Vec::new();
    }

    let mut out = Vec::new();
    for entry in fs::read_dir(&sdir).into_iter().flatten() {
        if let Ok(entry) = entry {
            let f = entry.path();
            if f.extension().map_or(false, |ext| ext == "jsonl") {
                if let Ok(metadata) = f.metadata() {
                    if let Ok(mtime_sys) = metadata.modified() {
                        let mtime = DateTime::<Local>::from(mtime_sys);
                        if let Some(sid) = f.file_stem().and_then(|s| s.to_str()).map(|s| s.to_string()) {
                            let title = session_title(&f);
                            out.push((mtime, sid, title, f));
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0)); // Newest first
    out
}
