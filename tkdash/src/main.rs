use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;

mod app;
mod panels;
mod theme;
mod tmux;
mod ui;

use app::App;
use theme::Theme;

fn main() -> Result<()> {
    let config_dir = {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        std::path::PathBuf::from(home).join(".config").join("tkdash")
    };
    let _ = std::fs::create_dir_all(&config_dir);

    let theme = Theme::load(&config_dir);
    let mut app = App::new(theme);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| ui::render(f, &app))?;

        // Poll with a short timeout so tick() fires regularly
        if event::poll(Duration::from_millis(500))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,

                    KeyCode::Char('r') => app.refresh_all(),

                    KeyCode::Char('?') => app.show_help = !app.show_help,

                    KeyCode::Char('c') => {
                        // Leave TUI, switch window, come back
                        disable_raw_mode()?;
                        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                        tmux::switch_window("calendar", "tkcal");
                        enable_raw_mode()?;
                        execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                        terminal.clear()?;
                        app.refresh_all();
                    }

                    KeyCode::Char('t') => {
                        disable_raw_mode()?;
                        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                        tmux::switch_window("tasks", "tktasks");
                        enable_raw_mode()?;
                        execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                        terminal.clear()?;
                        app.refresh_all();
                    }

                    KeyCode::Char('n') => {
                        disable_raw_mode()?;
                        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                        tmux::switch_window("notes", "tknotes");
                        enable_raw_mode()?;
                        execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                        terminal.clear()?;
                        app.refresh_all();
                    }

                    KeyCode::Char('s') => {
                        disable_raw_mode()?;
                        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                        tmux::switch_window("shell", "bash");
                        enable_raw_mode()?;
                        execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                        terminal.clear()?;
                    }

                    // Close help on any key when it's shown
                    _ if app.show_help => {
                        app.show_help = false;
                    }

                    _ => {}
                }
            }
        }

        app.tick();

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
