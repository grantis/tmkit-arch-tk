use chrono::{Local, NaiveDate, NaiveTime};
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct TodayPanel {
    pub events: Vec<CalEvent>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CalEvent {
    pub time: Option<String>,
    pub title: String,
    pub duration_min: Option<u32>,
    pub is_overdue: bool,
}

/// Minimal shape of tkcal's events.json.
/// We only care about fields we render — unknown fields are ignored.
#[derive(Debug, Deserialize)]
struct RawEvent {
    title: Option<String>,
    summary: Option<String>,
    start: Option<String>,
    end: Option<String>,
    #[serde(rename = "allDay")]
    all_day: Option<bool>,
}

pub fn load() -> TodayPanel {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let path = format!("{}/.config/tkcal/events.json", home);

    if !std::path::Path::new(&path).exists() {
        return TodayPanel {
            events: Vec::new(),
            error: Some("tkcal not installed — run install.sh to add it".into()),
        };
    }

    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => {
            return TodayPanel {
                events: Vec::new(),
                error: Some(format!("Could not read tkcal events: {}", e)),
            }
        }
    };

    let raw: Vec<RawEvent> = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => {
            return TodayPanel {
                events: Vec::new(),
                error: Some("Could not parse tkcal events.json".into()),
            }
        }
    };

    let today = Local::now().date_naive();
    let now_time = Local::now().time();
    let mut events: Vec<CalEvent> = Vec::new();

    for raw_ev in raw {
        let title = raw_ev
            .title
            .or(raw_ev.summary)
            .unwrap_or_else(|| "Untitled".into());

        // Parse start datetime to check if it's today
        let (is_today, time_str, is_overdue, duration_min) = if let Some(start) = &raw_ev.start {
            parse_event_start(start, &today, &now_time, raw_ev.end.as_deref())
        } else {
            (true, None, false, None)
        };

        if is_today {
            events.push(CalEvent {
                time: time_str,
                title,
                duration_min,
                is_overdue,
            });
        }
    }

    // Sort by time (None = all-day, sort first)
    events.sort_by(|a, b| a.time.cmp(&b.time));

    TodayPanel { events, error: None }
}

fn parse_event_start(
    start: &str,
    today: &NaiveDate,
    now_time: &NaiveTime,
    end: Option<&str>,
) -> (bool, Option<String>, bool, Option<u32>) {
    // Try full datetime: "2026-06-12T14:00:00"
    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(start, "%Y-%m-%dT%H:%M:%S") {
        let is_today = dt.date() == *today;
        let time_str = Some(dt.format("%H:%M").to_string());
        let is_overdue = dt.time() < *now_time && is_today;
        let duration = end.and_then(|e| {
            chrono::NaiveDateTime::parse_from_str(e, "%Y-%m-%dT%H:%M:%S")
                .ok()
                .map(|end_dt| {
                    let diff = end_dt.signed_duration_since(dt);
                    diff.num_minutes().max(0) as u32
                })
        });
        return (is_today, time_str, is_overdue, duration);
    }

    // Try date only: "2026-06-12"
    if let Ok(d) = chrono::NaiveDate::parse_from_str(start, "%Y-%m-%d") {
        return (d == *today, None, false, None);
    }

    (false, None, false, None)
}
