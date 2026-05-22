/// AI CLI provider — drives session discovery, resume commands, and UI colors.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    Gemini,
    Codex,
}

impl Default for Provider {
    fn default() -> Self { Self::Claude }
}

impl Provider {
    pub fn label(&self) -> &str {
        match self { Self::Claude => "C", Self::Gemini => "G", Self::Codex => "X" }
    }

    pub fn name(&self) -> &str {
        match self { Self::Claude => "claude", Self::Gemini => "gemini", Self::Codex => "codex" }
    }

    pub fn new_cmd(&self) -> &str {
        self.name()
    }

    pub fn resume_cmd(&self, id: &str) -> String {
        match self {
            Self::Claude => format!("claude --resume '{}'", id),
            Self::Gemini => "gemini".to_string(),
            Self::Codex  => format!("codex resume '{}'", id),
        }
    }

    /// argv split for use inside a multiplexer (no shell quoting needed)
    pub fn resume_argv(&self, id: &str) -> Vec<String> {
        match self {
            Self::Claude => vec!["claude".into(), "--resume".into(), id.to_string()],
            Self::Gemini => vec!["gemini".into()],
            Self::Codex  => vec!["codex".into(), "resume".into(), id.to_string()],
        }
    }

    pub fn can_manage_sessions(&self) -> bool {
        matches!(self, Self::Claude)
    }

    pub fn session_archive_argv(&self, id: &str) -> Option<Vec<String>> {
        match self {
            Self::Claude => Some(vec!["claude".into(), "session".into(), "archive".into(), id.to_string()]),
            _ => None,
        }
    }

    pub fn session_delete_argv(&self, id: &str) -> Option<Vec<String>> {
        match self {
            Self::Claude => Some(vec!["claude".into(), "session".into(), "delete".into(), id.to_string()]),
            _ => None,
        }
    }
}
