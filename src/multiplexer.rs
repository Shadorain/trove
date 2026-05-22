use std::env;
use std::path::Path;
use std::process::Command;
use crate::config::ZELLIJ_LAYOUT_ENV;

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MultiplexerKind {
    Auto,
    Herdr,
    Zellij,
    Tmux,
    None,
}

impl Default for MultiplexerKind {
    fn default() -> Self { Self::Auto }
}

#[derive(Debug, Clone)]
pub struct Multiplexer {
    pub kind: MultiplexerKind,
    pub layout: String,
}

impl Multiplexer {
    pub fn from_config(kind: MultiplexerKind, layout: String) -> Self {
        let kind = match kind {
            MultiplexerKind::Auto => {
                if env::var("HERDR_ENV").is_ok() { MultiplexerKind::Herdr }
                else if env::var("ZELLIJ").is_ok() { MultiplexerKind::Zellij }
                else if env::var("TMUX").is_ok() { MultiplexerKind::Tmux }
                else { MultiplexerKind::None }
            }
            other => other,
        };
        let layout = if layout.is_empty() { ZELLIJ_LAYOUT_ENV.clone() } else { layout };
        Self { kind, layout }
    }

    pub fn is_available(&self) -> bool {
        match self.kind {
            MultiplexerKind::Herdr  => env::var("HERDR_ENV").is_ok(),
            MultiplexerKind::Zellij => env::var("ZELLIJ").is_ok(),
            MultiplexerKind::Tmux   => env::var("TMUX").is_ok(),
            MultiplexerKind::None | MultiplexerKind::Auto => false,
        }
    }

    /// Open a pane/window in the multiplexer. Returns Some(message) for the status bar.
    pub fn open(
        &self,
        project_name: &str,
        project_path: &Path,
        where_to: &str,
        run_cmd: &[String],
    ) -> anyhow::Result<Option<String>> {
        if !self.is_available() {
            let msg = match self.kind {
                MultiplexerKind::Herdr  => "Not in Herdr",
                MultiplexerKind::Zellij => "Not in Zellij",
                MultiplexerKind::Tmux   => "Not in Tmux",
                MultiplexerKind::None | MultiplexerKind::Auto => "No multiplexer configured",
            };
            return Ok(Some(msg.to_string()));
        }
        match self.kind {
            MultiplexerKind::Herdr  => self.open_herdr(project_name, project_path, where_to, run_cmd),
            MultiplexerKind::Zellij => self.open_zellij(project_name, project_path, where_to, run_cmd),
            MultiplexerKind::Tmux   => self.open_tmux(project_name, project_path, where_to, run_cmd),
            MultiplexerKind::None | MultiplexerKind::Auto => Ok(Some("No multiplexer configured".into())),
        }
    }

    fn open_herdr(&self, name: &str, path: &Path, where_to: &str, run_cmd: &[String]) -> anyhow::Result<Option<String>> {
        let mut cmd = Command::new("herdr");
        cmd.arg("agent").arg("start").arg(name);
        cmd.arg("--cwd").arg(path);
        cmd.arg("--focus");
        match where_to {
            "right" => { cmd.arg("--split").arg("right"); }
            "down"  => { cmd.arg("--split").arg("down"); }
            _       => {} // "tab": no --split, herdr agent start opens in new tab context
        }
        if !run_cmd.is_empty() {
            cmd.arg("--").args(run_cmd);
        }
        cmd.spawn()?.wait()?;
        Ok(Some(format!("Opened in herdr {}", where_to)))
    }

    fn open_zellij(&self, name: &str, path: &Path, where_to: &str, run_cmd: &[String]) -> anyhow::Result<Option<String>> {
        let mut cmd = Command::new("zellij");
        cmd.arg("action");
        match where_to {
            "tab" => {
                cmd.arg("new-tab").arg("--name").arg(name).arg("--cwd").arg(path);
                if !self.layout.is_empty() && Path::new(&self.layout).exists() {
                    cmd.arg("--layout").arg(&self.layout);
                }
                cmd.arg("--").args(run_cmd);
            }
            "right" | "down" => {
                cmd.arg("new-pane").arg("-d").arg(where_to).arg("--cwd").arg(path).arg("--").args(run_cmd);
            }
            _ => return Ok(None),
        }
        cmd.spawn()?.wait()?;
        Ok(Some(format!("Opened in zellij {}", where_to)))
    }

    fn open_tmux(&self, name: &str, path: &Path, where_to: &str, run_cmd: &[String]) -> anyhow::Result<Option<String>> {
        let path_str = path.to_string_lossy();
        let shell_cmd = run_cmd.join(" ");
        match where_to {
            "tab" => {
                Command::new("tmux").args(["new-window", "-c", &path_str, "-n", name]).spawn()?.wait()?;
            }
            "right" => {
                Command::new("tmux").args(["split-window", "-h", "-c", &path_str]).spawn()?.wait()?;
            }
            "down" => {
                Command::new("tmux").args(["split-window", "-v", "-c", &path_str]).spawn()?.wait()?;
            }
            _ => return Ok(None),
        }
        if !shell_cmd.is_empty() {
            Command::new("tmux").args(["send-keys", &shell_cmd, "Enter"]).spawn()?.wait()?;
        }
        Ok(Some(format!("Opened in tmux {}", where_to)))
    }
}
