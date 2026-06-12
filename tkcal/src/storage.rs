use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

use crate::theme::config_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub title: String,
    pub date: String,
    pub time: Option<String>,
    pub duration_mins: u32,
    pub notes: String,
    pub recurring: Option<String>,
}

impl Event {
    pub fn new(title: String, date: String, time: Option<String>, duration_mins: u32, notes: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            date,
            time,
            duration_mins,
            notes,
            recurring: None,
        }
    }

    pub fn naive_date(&self) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(&self.date, "%Y-%m-%d").ok()
    }

    pub fn display_time(&self) -> String {
        self.time.clone().unwrap_or_else(|| "all-day".to_string())
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct EventStore {
    events: Vec<Event>,
}

fn events_path() -> PathBuf {
    config_dir().join("events.json")
}

pub fn load_events() -> Result<Vec<Event>> {
    let path = events_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("Could not read events file at {}", path.display()))?;
    let store: EventStore = serde_json::from_str(&content)
        .with_context(|| "Events file appears to be corrupted. Try deleting ~/.config/tkcal/events.json to start fresh.")?;
    Ok(store.events)
}

pub fn save_events(events: &[Event]) -> Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("Could not create config directory at {}", dir.display()))?;
    let path = events_path();
    let store = EventStore { events: events.to_vec() };
    let json = serde_json::to_string_pretty(&store)?;
    std::fs::write(&path, json)
        .with_context(|| format!("Could not save events to {}", path.display()))?;
    Ok(())
}
