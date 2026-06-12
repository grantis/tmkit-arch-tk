use anyhow::Result;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub background: String,
    pub surface: String,
    pub active_border: String,
    pub inactive_border: String,
    pub link: String,
    pub tag: String,
    pub heading: String,
    pub text: String,
    pub muted: String,
    pub selected_bg: String,
    pub daily_indicator: String,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: "#1e1e2e".into(),
            surface: "#313244".into(),
            active_border: "#cba6f7".into(),
            inactive_border: "#45475a".into(),
            link: "#89b4fa".into(),
            tag: "#a6e3a1".into(),
            heading: "#f9e2af".into(),
            text: "#cdd6f4".into(),
            muted: "#6c7086".into(),
            selected_bg: "#313244".into(),
            daily_indicator: "#fab387".into(),
        }
    }
}

impl Theme {
    pub fn load(config_dir: &Path) -> Self {
        let path = config_dir.join("theme.toml");
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(theme) = toml::from_str::<Theme>(&content) {
                    return theme;
                }
            }
        }
        Theme::default()
    }

    pub fn background(&self) -> Color {
        parse_color(&self.background)
    }
    pub fn surface(&self) -> Color {
        parse_color(&self.surface)
    }
    pub fn active_border(&self) -> Color {
        parse_color(&self.active_border)
    }
    pub fn inactive_border(&self) -> Color {
        parse_color(&self.inactive_border)
    }
    pub fn link(&self) -> Color {
        parse_color(&self.link)
    }
    pub fn tag(&self) -> Color {
        parse_color(&self.tag)
    }
    pub fn heading(&self) -> Color {
        parse_color(&self.heading)
    }
    pub fn text(&self) -> Color {
        parse_color(&self.text)
    }
    pub fn muted(&self) -> Color {
        parse_color(&self.muted)
    }
    pub fn selected_bg(&self) -> Color {
        parse_color(&self.selected_bg)
    }
    pub fn daily_indicator(&self) -> Color {
        parse_color(&self.daily_indicator)
    }
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            return Color::Rgb(r, g, b);
        }
    }
    Color::Reset
}
