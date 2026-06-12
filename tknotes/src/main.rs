use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::path::PathBuf;
use std::time::Duration;

mod app;
mod config;
mod editor;
mod index;
mod links;
mod notes;
mod search;
mod storage;
mod tags;
mod theme;
mod ui;

use app::App;
use config::Config;
use index::Index;
use notes::{create_daily_note, create_note};
use theme::Theme;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let config_dir = dirs_config_dir();
    let config = Config::load(&config_dir);
    let notes_dir = config.notes_dir_path();
    let theme = Theme::load(&config_dir);

    storage::ensure_dirs(&notes_dir, &config_dir)?;

    match args.get(1).map(String::as_str) {
        Some("new") => {
            let title = args.get(2).map(String::as_str).unwrap_or("Untitled");
            let path = create_note(&notes_dir, title)?;
            editor::open_in_editor(&path)?;
        }
        Some("daily") => {
            let tmpl = &config.daily_template;
            let tmpl_ref = if tmpl.is_empty() { None } else { Some(tmpl.as_str()) };
            let path = create_daily_note(&notes_dir, tmpl_ref)?;
            if args.get(2).map(String::as_str) == Some("--preview") {
                let content = std::fs::read_to_string(&path).unwrap_or_default();
                for line in content.lines().take(5) {
                    println!("{}", line);
                }
            } else {
                editor::open_in_editor(&path)?;
            }
        }
        Some("search") => {
            let query = args.get(2).map(String::as_str).unwrap_or("");
            let index = Index::build(&notes_dir)?;
            let results = search::search_plain(query, &index.notes);
            if results.is_empty() {
                println!("No results for '{}'", query);
            } else {
                for r in results {
                    println!("{}", r);
                }
            }
        }
        Some("list") => {
            let index = Index::build(&notes_dir)?;
            for note in &index.notes {
                println!("{}", note.title);
            }
        }
        Some("tags") => {
            let index = Index::build(&notes_dir)?;
            for (tag, count) in index.all_tags() {
                println!("#{} ({})", tag, count);
            }
        }
        _ => {
            // TUI mode
            run_tui(config, theme, notes_dir, config_dir)?;
        }
    }

    Ok(())
}

fn run_tui(config: Config, theme: Theme, notes_dir: PathBuf, config_dir: PathBuf) -> Result<()> {
    // Rebuild index on every launch (fast for a few hundred notes)
    let index = Index::build(&notes_dir).unwrap_or_default();
    let _ = storage::save_index(&index, &config_dir);

    // Create welcome note on first run
    if index.notes.is_empty() {
        let _ = storage::create_welcome_note(&notes_dir);
        // Reload so welcome note appears
    }
    let index = Index::build(&notes_dir).unwrap_or_default();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(config, theme, index, notes_dir, config_dir);

    loop {
        terminal.draw(|f| ui::render(f, &app))?;

        // Clear one-shot status message after first render
        app.status_message = None;

        if event::poll(Duration::from_millis(150))? {
            if let Event::Key(key) = event::read()? {
                app.handle_key(key.code, key.modifiers)?;
            }
        }

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn dirs_config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("tknotes")
}
