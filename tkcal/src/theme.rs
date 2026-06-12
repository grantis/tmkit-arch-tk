use anyhow::Result;
use ratatui::style::Color;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub today: Color,
    pub selected: Color,
    pub event_dot: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub success: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: Color::Rgb(0x1e, 0x1e, 0x2e),
            surface: Color::Rgb(0x31, 0x32, 0x44),
            today: Color::Rgb(0x89, 0xb4, 0xfa),
            selected: Color::Rgb(0xcb, 0xa6, 0xf7),
            event_dot: Color::Rgb(0xa6, 0xe3, 0xa1),
            text: Color::Rgb(0xcd, 0xd6, 0xf4),
            muted: Color::Rgb(0x6c, 0x70, 0x86),
            accent: Color::Rgb(0xf3, 0x8b, 0xa8),
            success: Color::Rgb(0xa6, 0xe3, 0xa1),
        }
    }
}

#[derive(Debug, Deserialize, Default)]
struct ThemeFile {
    background: Option<String>,
    surface: Option<String>,
    today: Option<String>,
    selected: Option<String>,
    event_dot: Option<String>,
    text: Option<String>,
    muted: Option<String>,
    accent: Option<String>,
    success: Option<String>,
}

fn parse_hex(s: &str) -> Option<Color> {
    let s = s.trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(Color::Rgb(r, g, b))
    } else {
        None
    }
}

pub fn load_theme() -> Result<Theme> {
    let path = theme_path();
    if !path.exists() {
        return Ok(Theme::default());
    }

    let content = std::fs::read_to_string(&path)?;
    let file: ThemeFile = toml::from_str(&content).unwrap_or_default();
    let mut theme = Theme::default();

    if let Some(c) = file.background.as_deref().and_then(parse_hex) {
        theme.background = c;
    }
    if let Some(c) = file.surface.as_deref().and_then(parse_hex) {
        theme.surface = c;
    }
    if let Some(c) = file.today.as_deref().and_then(parse_hex) {
        theme.today = c;
    }
    if let Some(c) = file.selected.as_deref().and_then(parse_hex) {
        theme.selected = c;
    }
    if let Some(c) = file.event_dot.as_deref().and_then(parse_hex) {
        theme.event_dot = c;
    }
    if let Some(c) = file.text.as_deref().and_then(parse_hex) {
        theme.text = c;
    }
    if let Some(c) = file.muted.as_deref().and_then(parse_hex) {
        theme.muted = c;
    }
    if let Some(c) = file.accent.as_deref().and_then(parse_hex) {
        theme.accent = c;
    }
    if let Some(c) = file.success.as_deref().and_then(parse_hex) {
        theme.success = c;
    }

    Ok(theme)
}

fn theme_path() -> PathBuf {
    dirs_next().join("theme.toml")
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join(".config").join("tkcal")
}

fn dirs_next() -> PathBuf {
    config_dir()
}
