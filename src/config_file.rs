use serde::Deserialize;
use std::fs;
use crate::config::HOME;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct TroveConfig {
    #[serde(default)]
    pub providers: ProvidersConfig,
    #[serde(default)]
    pub multiplexer: MultiplexerConfig,
    #[serde(default)]
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProvidersConfig {
    #[serde(default = "default_enabled_providers")]
    pub enabled: Vec<String>,
}

impl Default for ProvidersConfig {
    fn default() -> Self { Self { enabled: default_enabled_providers() } }
}

fn default_enabled_providers() -> Vec<String> {
    vec!["claude".into(), "gemini".into(), "codex".into()]
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct MultiplexerConfig {
    #[serde(rename = "type", default)]
    pub kind: String,  // "zellij" | "tmux" | "none" | "" (auto-detect)
    #[serde(default)]
    pub layout: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_sort")]
    pub sort: String,  // "activity" | "name" | "provider"
}

impl Default for UiConfig {
    fn default() -> Self { Self { sort: default_sort() } }
}

fn default_sort() -> String { "activity".into() }

pub fn load_config() -> TroveConfig {
    let path = HOME.join(".config").join("trove").join("config.toml");
    if path.exists() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = toml::from_str::<TroveConfig>(&content) {
                return cfg;
            }
        }
    }
    TroveConfig::default()
}
