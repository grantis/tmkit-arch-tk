use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use std::path::PathBuf;
use std::time::Duration;

use crate::config::Config;
use crate::editor::open_in_editor;
use crate::index::Index;
use crate::notes::{create_daily_note, create_note, delete_note, rename_note, Note};
use crate::search::{search, SearchResult};
use crate::theme::Theme;

#[derive(Debug, Clone, PartialEq)]
pub enum Pane {
    List,
    Preview,
    Backlinks,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    Search,
    NewNote,
    RenameNote,
    TagFilter,
    DeleteConfirm,
    Help,
}

pub struct App {
    pub config: Config,
    pub theme: Theme,
    pub index: Index,
    pub notes_dir: PathBuf,
    pub config_dir: PathBuf,

    pub focused_pane: Pane,
    pub mode: AppMode,

    // Note list
    pub list_offset: usize,
    pub selected: usize,
    pub tag_filter: Option<String>,

    // Preview scroll
    pub preview_scroll: usize,
    pub preview_col: usize,   // for link-following cursor col

    // Search
    pub search_query: String,
    pub search_results: Vec<SearchResult>,
    pub search_selected: usize,

    // Input fields
    pub input_buffer: String,

    // Link navigation history (stack of note indices)
    pub nav_history: Vec<usize>,

    pub should_quit: bool,
    pub status_message: Option<String>,
    pub needs_rebuild: bool,
}

impl App {
    pub fn new(config: Config, theme: Theme, index: Index, notes_dir: PathBuf, config_dir: PathBuf) -> Self {
        Self {
            config,
            theme,
            index,
            notes_dir,
            config_dir,
            focused_pane: Pane::List,
            mode: AppMode::Normal,
            list_offset: 0,
            selected: 0,
            tag_filter: None,
            preview_scroll: 0,
            preview_col: 0,
            search_query: String::new(),
            search_results: Vec::new(),
            search_selected: 0,
            input_buffer: String::new(),
            nav_history: Vec::new(),
            should_quit: false,
            status_message: None,
            needs_rebuild: false,
        }
    }

    pub fn visible_notes(&self) -> Vec<&Note> {
        match &self.tag_filter {
            Some(tag) => self.index.filter_by_tag(tag),
            None => self.index.notes.iter().collect(),
        }
    }

    pub fn current_note(&self) -> Option<&Note> {
        let notes = self.visible_notes();
        notes.get(self.selected).copied()
    }

    pub fn current_note_content(&self) -> String {
        self.current_note()
            .and_then(|n| std::fs::read_to_string(&n.path).ok())
            .unwrap_or_default()
    }

    pub fn current_backlinks(&self) -> Vec<&Note> {
        if let Some(note) = self.current_note() {
            let slug = note.filename.trim_end_matches(".md");
            self.index.backlinks(slug)
        } else {
            Vec::new()
        }
    }

    fn clamp_selected(&mut self) {
        let len = self.visible_notes().len();
        if len == 0 {
            self.selected = 0;
        } else if self.selected >= len {
            self.selected = len - 1;
        }
    }

    fn rebuild_index(&mut self) {
        match Index::build(&self.notes_dir) {
            Ok(idx) => {
                self.index = idx;
                let _ = crate::storage::save_index(&self.index, &self.config_dir);
            }
            Err(e) => {
                self.status_message = Some(format!("Index rebuild failed: {}", e));
            }
        }
        self.needs_rebuild = false;
    }

    pub fn handle_key(&mut self, key: KeyCode, modifiers: KeyModifiers) -> Result<()> {
        match self.mode {
            AppMode::Normal => self.handle_normal(key, modifiers),
            AppMode::Search => self.handle_search(key),
            AppMode::NewNote => self.handle_input(key, "new_note"),
            AppMode::RenameNote => self.handle_input(key, "rename_note"),
            AppMode::TagFilter => self.handle_tag_filter(key),
            AppMode::DeleteConfirm => self.handle_delete_confirm(key),
            AppMode::Help => {
                // Any key closes help
                self.mode = AppMode::Normal;
                Ok(())
            }
        }
    }

    fn handle_normal(&mut self, key: KeyCode, _modifiers: KeyModifiers) -> Result<()> {
        match (&self.focused_pane, key) {
            // Quit
            (_, KeyCode::Char('q')) => {
                self.should_quit = true;
            }

            // Help overlay
            (_, KeyCode::Char('?')) => {
                self.mode = AppMode::Help;
            }

            // Tab cycles focus
            (_, KeyCode::Tab) => {
                self.focused_pane = match self.focused_pane {
                    Pane::List => Pane::Preview,
                    Pane::Preview => Pane::Backlinks,
                    Pane::Backlinks => Pane::List,
                };
            }

            // Navigation in list pane
            (Pane::List, KeyCode::Down | KeyCode::Char('j')) => {
                let len = self.visible_notes().len();
                if len > 0 && self.selected + 1 < len {
                    self.selected += 1;
                    self.preview_scroll = 0;
                }
            }
            (Pane::List, KeyCode::Up | KeyCode::Char('k')) => {
                if self.selected > 0 {
                    self.selected -= 1;
                    self.preview_scroll = 0;
                }
            }

            // Navigation in preview pane
            (Pane::Preview, KeyCode::Down | KeyCode::Char('j')) => {
                self.preview_scroll = self.preview_scroll.saturating_add(1);
            }
            (Pane::Preview, KeyCode::Up | KeyCode::Char('k')) => {
                self.preview_scroll = self.preview_scroll.saturating_sub(1);
            }

            // Open in editor (Enter or e)
            (_, KeyCode::Enter) | (_, KeyCode::Char('e')) => {
                if let Some(note) = self.current_note() {
                    let path = note.path.clone();
                    open_in_editor(&path)?;
                    self.rebuild_index();
                    self.clamp_selected();
                }
            }

            // New note
            (_, KeyCode::Char('n')) => {
                self.input_buffer = String::new();
                self.mode = AppMode::NewNote;
            }

            // Daily note
            (_, KeyCode::Char('d')) => {
                let tmpl = self.config.daily_template.clone();
                let tmpl_ref = if tmpl.is_empty() { None } else { Some(tmpl.as_str()) };
                match create_daily_note(&self.notes_dir, tmpl_ref) {
                    Ok(path) => {
                        open_in_editor(&path)?;
                        self.rebuild_index();
                        self.clamp_selected();
                    }
                    Err(e) => {
                        self.status_message = Some(format!("Could not create daily note: {}", e));
                    }
                }
            }

            // Rename
            (Pane::List, KeyCode::Char('r')) => {
                if let Some(note) = self.current_note() {
                    self.input_buffer = note.title.clone();
                    self.mode = AppMode::RenameNote;
                }
            }

            // Delete
            (Pane::List, KeyCode::Char('D')) => {
                if self.current_note().is_some() {
                    self.mode = AppMode::DeleteConfirm;
                }
            }

            // Search
            (_, KeyCode::Char('/')) => {
                self.search_query = String::new();
                self.search_results = Vec::new();
                self.search_selected = 0;
                self.mode = AppMode::Search;
            }

            // Tag filter
            (_, KeyCode::Char('t')) => {
                self.mode = AppMode::TagFilter;
            }

            // Clear tag filter
            (_, KeyCode::Char('T')) => {
                self.tag_filter = None;
                self.selected = 0;
                self.status_message = Some("Tag filter cleared".to_string());
            }

            // Follow wiki link
            (Pane::Preview, KeyCode::Char('l')) => {
                self.follow_link_at_cursor();
            }

            // Go back in link history
            (_, KeyCode::Char('b')) => {
                if let Some(prev) = self.nav_history.pop() {
                    self.selected = prev;
                    self.preview_scroll = 0;
                } else {
                    self.status_message = Some("No link history".to_string());
                }
            }

            _ => {}
        }
        Ok(())
    }

    fn follow_link_at_cursor(&mut self) {
        let content = self.current_note_content();
        let lines: Vec<&str> = content.lines().collect();
        if let Some(line) = lines.get(self.preview_scroll) {
            // For simplicity, find first [[link]] on the visible line
            if let Some(target) = crate::links::link_at_offset(line, 0) {
                let notes = self.visible_notes();
                if let Some(pos) = notes.iter().position(|n| {
                    n.filename.trim_end_matches(".md").to_lowercase() == target.to_lowercase()
                        || n.title.to_lowercase() == target.to_lowercase()
                }) {
                    self.nav_history.push(self.selected);
                    self.selected = pos;
                    self.preview_scroll = 0;
                } else {
                    self.status_message = Some(format!("Note '{}' not found", target));
                }
            }
        }
    }

    fn handle_search(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Esc => {
                self.mode = AppMode::Normal;
            }
            KeyCode::Enter => {
                if let Some(result) = self.search_results.get(self.search_selected) {
                    let idx = result.note_idx;
                    self.mode = AppMode::Normal;
                    // Find index in full list
                    let target_path = self.index.notes.get(idx).map(|n| n.path.clone());
                    if let Some(path) = target_path {
                        if let Some(pos) = self.index.notes.iter().position(|n| n.path == path) {
                            self.selected = pos;
                            self.preview_scroll = 0;
                        }
                    }
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.search_selected + 1 < self.search_results.len() {
                    self.search_selected += 1;
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.search_selected = self.search_selected.saturating_sub(1);
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.run_search();
            }
            KeyCode::Char(c) => {
                self.search_query.push(c);
                self.run_search();
            }
            _ => {}
        }
        Ok(())
    }

    fn run_search(&mut self) {
        self.search_results = search(&self.search_query, &self.index.notes);
        self.search_selected = 0;
    }

    fn handle_input(&mut self, key: KeyCode, action: &str) -> Result<()> {
        match key {
            KeyCode::Esc => {
                self.mode = AppMode::Normal;
                self.input_buffer = String::new();
            }
            KeyCode::Enter => {
                let title = self.input_buffer.trim().to_string();
                if !title.is_empty() {
                    match action {
                        "new_note" => {
                            match create_note(&self.notes_dir, &title) {
                                Ok(path) => {
                                    self.mode = AppMode::Normal;
                                    self.input_buffer = String::new();
                                    self.rebuild_index();
                                    open_in_editor(&path)?;
                                    self.rebuild_index();
                                    self.clamp_selected();
                                }
                                Err(e) => {
                                    self.status_message = Some(format!("Could not create note: {}", e));
                                    self.mode = AppMode::Normal;
                                }
                            }
                        }
                        "rename_note" => {
                            if let Some(note) = self.current_note() {
                                let old_path = note.path.clone();
                                match rename_note(&old_path, &title) {
                                    Ok(_) => {
                                        self.mode = AppMode::Normal;
                                        self.input_buffer = String::new();
                                        self.rebuild_index();
                                        self.clamp_selected();
                                    }
                                    Err(e) => {
                                        self.status_message = Some(format!("Rename failed: {}", e));
                                        self.mode = AppMode::Normal;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            KeyCode::Char(c) => {
                self.input_buffer.push(c);
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_tag_filter(&mut self, key: KeyCode) -> Result<()> {
        let tags: Vec<(String, usize)> = self.index.all_tags();
        match key {
            KeyCode::Esc => {
                self.mode = AppMode::Normal;
            }
            KeyCode::Enter => {
                // Use input buffer as tag filter
                let tag = self.input_buffer.trim().to_string();
                if !tag.is_empty() {
                    self.tag_filter = Some(tag);
                    self.selected = 0;
                }
                self.mode = AppMode::Normal;
                self.input_buffer = String::new();
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            KeyCode::Char(c) => {
                self.input_buffer.push(c);
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_delete_confirm(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                if let Some(note) = self.current_note() {
                    let path = note.path.clone();
                    match delete_note(&path) {
                        Ok(_) => {
                            self.status_message = Some("Note deleted".to_string());
                            self.rebuild_index();
                            self.clamp_selected();
                        }
                        Err(e) => {
                            self.status_message = Some(format!("Delete failed: {}", e));
                        }
                    }
                }
                self.mode = AppMode::Normal;
            }
            _ => {
                self.mode = AppMode::Normal;
                self.status_message = Some("Delete cancelled".to_string());
            }
        }
        Ok(())
    }
}
