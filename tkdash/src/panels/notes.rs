use chrono::Local;

#[derive(Debug, Clone)]
pub struct NotesPanel {
    pub lines: Vec<String>,
    pub last_modified: Option<String>,
    pub error: Option<String>,
}

pub fn load() -> NotesPanel {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let today = Local::now().format("%Y-%m-%d").to_string();
    let path = format!("{}/notes/{}.md", home, today);

    if !std::path::Path::new(&path).exists() {
        return NotesPanel {
            lines: Vec::new(),
            last_modified: None,
            error: Some("No daily note yet — press 'n' to create one".into()),
        };
    }

    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => {
            return NotesPanel {
                lines: Vec::new(),
                last_modified: None,
                error: Some(format!("Could not read daily note: {}", e)),
            }
        }
    };

    let last_modified = std::path::Path::new(&path)
        .metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .map(|t| {
            let dt: chrono::DateTime<Local> = t.into();
            dt.format("%H:%M").to_string()
        });

    // Skip the title line (# ...) and collect first 5 non-empty content lines
    let lines: Vec<String> = content
        .lines()
        .filter(|l| {
            let trimmed = l.trim();
            !trimmed.is_empty()
                && !trimmed.starts_with("# ")
                && !trimmed.starts_with("## ")
                && !trimmed.starts_with("### ")
        })
        .map(|l| {
            // Strip markdown list markers for cleaner preview
            let trimmed = l.trim();
            if let Some(rest) = trimmed.strip_prefix("- ") {
                format!("> {}", rest)
            } else if let Some(rest) = trimmed.strip_prefix("* ") {
                format!("> {}", rest)
            } else {
                trimmed.to_string()
            }
        })
        .take(5)
        .collect();

    NotesPanel {
        lines,
        last_modified,
        error: None,
    }
}
