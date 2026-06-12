use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub notes_dir: String,
    pub editor: String,
    pub daily_template: String,
    pub theme: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            notes_dir: "~/notes".into(),
            editor: String::new(),
            daily_template: String::new(),
            theme: "catppuccin-mocha".into(),
        }
    }
}

impl Config {
    pub fn load(config_dir: &Path) -> Self {
        let path = config_dir.join("config.toml");
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str::<Config>(&content) {
                    return cfg;
                }
            }
        }
        Config::default()
    }

    pub fn save(&self, config_dir: &Path) -> Result<()> {
        let path = config_dir.join("config.toml");
        let content = toml::to_string_pretty(self).context("Failed to serialise config")?;
        std::fs::write(&path, content).context("Failed to write config.toml")
    }

    /// Expand ~/  to the home directory.
    pub fn notes_dir_path(&self) -> PathBuf {
        expand_tilde(&self.notes_dir)
    }
}

pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(stripped) = path.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(stripped);
        }
    }
    PathBuf::from(path)
}
