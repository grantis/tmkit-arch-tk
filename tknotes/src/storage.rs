use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::index::Index;

pub fn cache_path(config_dir: &Path) -> PathBuf {
    config_dir.join("index.json")
}

pub fn save_index(index: &Index, config_dir: &Path) -> Result<()> {
    let path = cache_path(config_dir);
    let json = serde_json::to_string_pretty(index).context("Failed to serialise index")?;
    std::fs::write(&path, json).with_context(|| format!("Failed to write index to {}", path.display()))
}

pub fn load_index(config_dir: &Path) -> Option<Index> {
    let path = cache_path(config_dir);
    let content = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&content).ok()
}

/// Ensure notes_dir and config_dir exist.
pub fn ensure_dirs(notes_dir: &Path, config_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(notes_dir)
        .with_context(|| format!("Cannot create notes directory: {}", notes_dir.display()))?;
    std::fs::create_dir_all(config_dir)
        .with_context(|| format!("Cannot create config directory: {}", config_dir.display()))?;
    Ok(())
}

/// Create the welcome note on first run.
pub fn create_welcome_note(notes_dir: &Path) -> Result<()> {
    let path = notes_dir.join("welcome.md");
    if path.exists() {
        return Ok(());
    }
    let content = r#"# Welcome to tknotes

tknotes is a terminal notes app built on plain Markdown files.
Your notes live in ~/notes/ and are just .md files — portable and yours forever.

## Getting started

- Press **n** to create a new note
- Press **d** to open today's daily note
- Press **/** to search all your notes
- Press **e** to open a note in your editor
- Press **?** to see all keyboard shortcuts

## Wiki links

You can link between notes using [[double brackets]].
Press **l** with your cursor on a link to follow it.
The right panel shows all notes that link to the current one.

## Tags

Add #tags anywhere in a note body.
Press **t** to filter notes by tag.

## Daily notes

Press **d** every day to open a fresh daily note.
Daily notes are named YYYY-MM-DD.md and sorted at the top of the list.

Happy writing!
"#;
    std::fs::write(&path, content).context("Failed to create welcome note")
}
