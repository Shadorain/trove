use serde::Deserialize;
use std::fs;
use crate::config::HOME;
use crate::provider::Provider;
use crate::multiplexer::MultiplexerKind;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortMode {
    Activity,
    Name,
    Provider,
}

impl Default for SortMode {
    fn default() -> Self { Self::Activity }
}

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
    pub kind: MultiplexerKind,
    #[serde(default)]
    pub layout: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UiConfig {
    #[serde(default)]
    pub sort: SortMode,
    #[serde(default)]
    pub default_provider: Provider,
}

impl Default for UiConfig {
    fn default() -> Self { Self { sort: SortMode::default(), default_provider: Provider::default() } }
}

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
