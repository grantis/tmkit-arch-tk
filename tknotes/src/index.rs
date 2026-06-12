use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;
use walkdir::WalkDir;

use crate::notes::Note;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Index {
    pub notes: Vec<Note>,
}

impl Index {
    pub fn build(notes_dir: &Path) -> Result<Self> {
        let mut notes = Vec::new();

        for entry in WalkDir::new(notes_dir)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("md") {
                match Note::from_file(path) {
                    Ok(note) => notes.push(note),
                    Err(e) => eprintln!("Warning: could not read {}: {}", path.display(), e),
                }
            }
        }

        // Sort: daily notes by date desc, then alphabetically
        notes.sort_by(|a, b| {
            b.modified.cmp(&a.modified)
        });

        Ok(Index { notes })
    }

    /// Find a note by its slug/title (used for wiki-link following).
    pub fn find_by_slug(&self, slug: &str) -> Option<&Note> {
        let slug_lower = slug.to_lowercase();
        self.notes.iter().find(|n| {
            n.filename.trim_end_matches(".md").to_lowercase() == slug_lower
                || n.title.to_lowercase() == slug_lower
        })
    }

    /// Return all notes that link to the given filename (without .md).
    pub fn backlinks(&self, target: &str) -> Vec<&Note> {
        let target_lower = target.to_lowercase();
        self.notes
            .iter()
            .filter(|n| {
                n.links
                    .iter()
                    .any(|l| l.to_lowercase() == target_lower)
            })
            .collect()
    }

    /// All unique tags with counts.
    pub fn all_tags(&self) -> Vec<(String, usize)> {
        let tags_vecs: Vec<Vec<String>> = self.notes.iter().map(|n| n.tags.clone()).collect();
        crate::tags::all_tags(&tags_vecs)
    }

    pub fn filter_by_tag(&self, tag: &str) -> Vec<&Note> {
        let tag_lower = tag.to_lowercase();
        self.notes
            .iter()
            .filter(|n| n.tags.iter().any(|t| t.to_lowercase() == tag_lower))
            .collect()
    }

    pub fn today_note(&self) -> Option<&Note> {
        let today = crate::notes::daily_filename();
        self.notes.iter().find(|n| n.filename == today)
    }
}
