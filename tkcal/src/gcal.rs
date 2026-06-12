use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::theme::config_dir;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GcalConfig {
    pub email: String,
    pub calendar_name: String,
    pub sync_interval_mins: u32,
    pub storage_path: String,
    pub last_synced: Option<String>,
    pub last_error: Option<String>,
}

impl GcalConfig {
    pub fn with_defaults() -> Self {
        Self {
            email: String::new(),
            calendar_name: "primary".to_string(),
            sync_interval_mins: 30,
            storage_path: format!(
                "{}/.local/share/khal/calendars",
                std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
            ),
            last_synced: None,
            last_error: None,
        }
    }
}

fn gcal_path() -> PathBuf {
    config_dir().join("gcal.toml")
}

pub fn load_gcal_config() -> Result<GcalConfig> {
    let path = gcal_path();
    if !path.exists() {
        return Ok(GcalConfig::with_defaults());
    }
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("Could not read gcal config at {}", path.display()))?;
    let cfg: GcalConfig = toml::from_str(&content)
        .unwrap_or_else(|_| GcalConfig::with_defaults());
    Ok(cfg)
}

pub fn save_gcal_config(cfg: &GcalConfig) -> Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("Could not create config directory at {}", dir.display()))?;
    let path = gcal_path();
    let content = toml::to_string_pretty(cfg)?;
    std::fs::write(&path, content)
        .with_context(|| format!("Could not save gcal config to {}", path.display()))?;
    Ok(())
}
