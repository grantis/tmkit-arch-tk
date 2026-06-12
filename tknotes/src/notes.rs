use anyhow::{Context, Result};
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use slug::slugify;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::links::extract_links;
use crate::tags::extract_tags;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub filename: String,
    pub title: String,
    pub path: PathBuf,
    pub tags: Vec<String>,
    pub links: Vec<String>,
    pub modified: DateTime<Utc>,
    pub preview: String,
}

impl Note {
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read note: {}", path.display()))?;

        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let title = extract_title(&content, &filename);
        let tags = extract_tags(&content);
        let links = extract_links(&content);
        let preview = content.chars().take(100).collect::<String>().replace('\n', " ");

        let modified = path
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .map(|t| DateTime::<Utc>::from(t))
            .unwrap_or_else(Utc::now);

        Ok(Note {
            id: Uuid::new_v4().to_string(),
            filename,
            title,
            path: path.to_path_buf(),
            tags,
            links,
            modified,
            preview,
        })
    }

    pub fn is_daily(&self) -> bool {
        // YYYY-MM-DD.md pattern
        let name = self.filename.trim_end_matches(".md");
        name.len() == 10 && name.chars().nth(4) == Some('-') && name.chars().nth(7) == Some('-')
    }
}

fn extract_title(content: &str, filename: &str) -> String {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(stripped) = trimmed.strip_prefix("# ") {
            return stripped.trim().to_string();
        }
    }
    // Fall back to filename without extension
    filename
        .trim_end_matches(".md")
        .replace('-', " ")
        .replace('_', " ")
}

pub fn note_filename(title: &str) -> String {
    format!("{}.md", slugify(title))
}

pub fn daily_filename() -> String {
    Local::now().format("%Y-%m-%d.md").to_string()
}

pub fn daily_title() -> String {
    Local::now().format("%B %-d %Y").to_string()
}

pub fn create_note(notes_dir: &Path, title: &str) -> Result<PathBuf> {
    let filename = note_filename(title);
    let path = notes_dir.join(&filename);

    if !path.exists() {
        let content = format!("# {}\n\n", title);
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to create note: {}", path.display()))?;
    }

    Ok(path)
}

pub fn create_daily_note(notes_dir: &Path, template: Option<&str>) -> Result<PathBuf> {
    let filename = daily_filename();
    let path = notes_dir.join(&filename);
    let title = daily_title();

    if !path.exists() {
        let content = match template {
            Some(tmpl_path) if !tmpl_path.is_empty() => {
                let tmpl = std::fs::read_to_string(tmpl_path)
                    .unwrap_or_else(|_| default_daily_template(&title));
                tmpl
            }
            _ => default_daily_template(&title),
        };
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to create daily note: {}", path.display()))?;
    }

    Ok(path)
}

fn default_daily_template(title: &str) -> String {
    format!(
        "# {}\n\n## Today\n\n\n\n## Notes\n\n\n\n## Done\n\n\n",
        title
    )
}

pub fn rename_note(path: &Path, new_title: &str) -> Result<PathBuf> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let new_filename = note_filename(new_title);
    let new_path = dir.join(&new_filename);

    std::fs::rename(path, &new_path)
        .with_context(|| format!("Failed to rename note to {}", new_filename))?;

    Ok(new_path)
}

pub fn delete_note(path: &Path) -> Result<()> {
    std::fs::remove_file(path)
        .with_context(|| format!("Failed to delete note: {}", path.display()))
}
