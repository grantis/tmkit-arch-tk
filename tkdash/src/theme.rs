use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub background: String,
    pub surface: String,
    pub panel_border: String,
    pub active_border: String,
    pub header: String,
    pub datetime: String,
    pub event_time: String,
    pub task_high: String,
    pub task_med: String,
    pub task_low: String,
    pub note_preview: String,
    pub bar_fill: String,
    pub bar_empty: String,
    pub muted: String,
    pub text: String,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: "#1e1e2e".into(),
            surface: "#313244".into(),
            panel_border: "#45475a".into(),
            active_border: "#cba6f7".into(),
            header: "#cba6f7".into(),
            datetime: "#f9e2af".into(),
            event_time: "#89b4fa".into(),
            task_high: "#f38ba8".into(),
            task_med: "#fab387".into(),
            task_low: "#a6e3a1".into(),
            note_preview: "#cdd6f4".into(),
            bar_fill: "#89b4fa".into(),
            bar_empty: "#313244".into(),
            muted: "#6c7086".into(),
            text: "#cdd6f4".into(),
        }
    }
}

impl Theme {
    pub fn load(config_dir: &Path) -> Self {
        let path = config_dir.join("theme.toml");
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(t) = toml::from_str::<Theme>(&content) {
                    return t;
                }
            }
        }
        Theme::default()
    }

    pub fn background(&self) -> Color { parse_color(&self.background) }
    pub fn surface(&self) -> Color { parse_color(&self.surface) }
    pub fn panel_border(&self) -> Color { parse_color(&self.panel_border) }
    pub fn active_border(&self) -> Color { parse_color(&self.active_border) }
    pub fn header(&self) -> Color { parse_color(&self.header) }
    pub fn datetime(&self) -> Color { parse_color(&self.datetime) }
    pub fn event_time(&self) -> Color { parse_color(&self.event_time) }
    pub fn task_high(&self) -> Color { parse_color(&self.task_high) }
    pub fn task_med(&self) -> Color { parse_color(&self.task_med) }
    pub fn task_low(&self) -> Color { parse_color(&self.task_low) }
    pub fn note_preview(&self) -> Color { parse_color(&self.note_preview) }
    pub fn bar_fill(&self) -> Color { parse_color(&self.bar_fill) }
    pub fn bar_empty(&self) -> Color { parse_color(&self.bar_empty) }
    pub fn muted(&self) -> Color { parse_color(&self.muted) }
    pub fn text(&self) -> Color { parse_color(&self.text) }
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
