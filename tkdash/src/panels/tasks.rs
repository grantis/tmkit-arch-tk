use chrono::Local;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct TasksPanel {
    pub tasks: Vec<DashTask>,
    pub total: usize,
    pub done_today: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DashTask {
    pub title: String,
    pub project: Option<String>,
    pub priority: Priority,
    pub is_overdue: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Priority {
    High,
    Med,
    Low,
    None,
}

#[derive(Debug, Deserialize)]
struct RawTask {
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    project: Option<String>,
    due: Option<String>,
    completed_at: Option<String>,
}

pub fn load() -> TasksPanel {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let path = format!("{}/.config/tktasks/tasks.json", home);

    if !std::path::Path::new(&path).exists() {
        return TasksPanel {
            tasks: Vec::new(),
            total: 0,
            done_today: 0,
            error: Some("tktasks not installed — run install.sh to add it".into()),
        };
    }

    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => {
            return TasksPanel {
                tasks: Vec::new(),
                total: 0,
                done_today: 0,
                error: Some(format!("Could not read tasks: {}", e)),
            }
        }
    };

    let raw: Vec<RawTask> = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => {
            return TasksPanel {
                tasks: Vec::new(),
                total: 0,
                done_today: 0,
                error: Some("Could not parse tasks.json".into()),
            }
        }
    };

    let today = Local::now().date_naive();
    let now = Local::now().naive_local();

    let mut open_tasks: Vec<DashTask> = Vec::new();
    let mut done_today = 0usize;

    for raw in raw {
        let status = raw.status.as_deref().unwrap_or("open");
        let title = raw
            .title
            .or(raw.description)
            .unwrap_or_else(|| "Untitled".into());

        if status == "done" || status == "completed" {
            // Count if completed today
            if let Some(completed_at) = &raw.completed_at {
                if completed_at.starts_with(&today.format("%Y-%m-%d").to_string()) {
                    done_today += 1;
                }
            }
            continue;
        }

        let priority = match raw.priority.as_deref().unwrap_or("").to_lowercase().as_str() {
            "high" | "h" => Priority::High,
            "medium" | "med" | "m" => Priority::Med,
            "low" | "l" => Priority::Low,
            _ => Priority::None,
        };

        let is_overdue = raw
            .due
            .as_deref()
            .and_then(|d| chrono::NaiveDateTime::parse_from_str(d, "%Y-%m-%dT%H:%M:%S").ok())
            .map(|dt| dt < now)
            .unwrap_or(false);

        open_tasks.push(DashTask {
            title,
            project: raw.project,
            priority,
            is_overdue,
        });
    }

    // Sort: overdue first, then HIGH → MED → LOW → None
    open_tasks.sort_by(|a, b| {
        b.is_overdue
            .cmp(&a.is_overdue)
            .then(priority_order(&a.priority).cmp(&priority_order(&b.priority)))
    });

    let total = open_tasks.len();
    let tasks = open_tasks.into_iter().take(5).collect();

    TasksPanel {
        tasks,
        total,
        done_today,
        error: None,
    }
}

fn priority_order(p: &Priority) -> u8 {
    match p {
        Priority::High => 0,
        Priority::Med => 1,
        Priority::Low => 2,
        Priority::None => 3,
    }
}
