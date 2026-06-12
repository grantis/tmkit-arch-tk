mod app;
mod calendar;
mod gcal;
mod storage;
mod theme;
mod ui;

use anyhow::Result;
use app::{App, Modal};
use chrono::NaiveDate;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{env, io};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("add") => cmd_add(&args),
        Some("today") => cmd_today(),
        Some("week") => cmd_week(),
        Some("search") => cmd_search(&args),
        _ => run_tui(),
    }
}

fn cmd_add(args: &[String]) -> Result<()> {
    if args.len() < 4 {
        eprintln!("Usage: tkcal add \"title\" YYYY-MM-DD [HH:MM]");
        std::process::exit(1);
    }
    let title = args[2].clone();
    let date = args[3].clone();
    let time = args.get(4).cloned();

    // Validate date
    if NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_err() {
        eprintln!("Invalid date: {}. Use YYYY-MM-DD format.", date);
        std::process::exit(1);
    }

    let mut events = storage::load_events().unwrap_or_default();
    let event = storage::Event::new(title.clone(), date.clone(), time, 60, String::new());
    events.push(event);
    events.sort_by(|a, b| a.date.cmp(&b.date));
    storage::save_events(&events)?;
    println!("Added: {} on {}", title, date);
    Ok(())
}

fn cmd_today() -> Result<()> {
    let today = chrono::Local::now().date_naive();
    let events = storage::load_events().unwrap_or_default();
    let todays = calendar::events_for_date(&events, today);
    if todays.is_empty() {
        println!("No events today.");
    } else {
        println!("Today — {} {} {}:", calendar::short_weekday(today.weekday()), calendar::month_name(today.month()), today.day());
        for e in &todays {
            println!("  {}  {}  ({}m)", e.display_time(), e.title, e.duration_mins);
            if !e.notes.is_empty() {
                println!("      {}", e.notes);
            }
        }
    }
    Ok(())
}

fn cmd_week() -> Result<()> {
    use chrono::Datelike;
    let today = chrono::Local::now().date_naive();
    let days = calendar::week_days(today);
    let events = storage::load_events().unwrap_or_default();
    let mut any = false;
    for day in &days {
        let evs = calendar::events_for_date(&events, *day);
        if !evs.is_empty() {
            println!("{} {} {}:", calendar::short_weekday(day.weekday()), calendar::month_name(day.month()), day.day());
            for e in &evs {
                println!("  {}  {}  ({}m)", e.display_time(), e.title, e.duration_mins);
            }
            any = true;
        }
    }
    if !any {
        println!("No events this week.");
    }
    Ok(())
}

fn cmd_search(args: &[String]) -> Result<()> {
    if args.len() < 3 {
        eprintln!("Usage: tkcal search \"query\"");
        std::process::exit(1);
    }
    let query = &args[2];
    let events = storage::load_events().unwrap_or_default();
    let results = calendar::search_events(&events, query);
    if results.is_empty() {
        println!("No events matching \"{}\".", query);
    } else {
        for e in &results {
            println!("{}  {}  {}  ({}m)", e.date, e.display_time(), e.title, e.duration_mins);
        }
    }
    Ok(())
}

fn run_tui() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new().unwrap_or_else(|e| {
        // Can't show TUI yet, print to stderr
        eprintln!("Failed to start tkcal: {}", e);
        std::process::exit(1);
    });

    let result = run_event_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
    Ok(())
}

fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            handle_key(app, key.code)?;
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyCode) -> Result<()> {
    match &app.modal.clone() {
        Modal::None => handle_key_normal(app, key)?,
        Modal::AddEvent => handle_key_event_form(app, key, None)?,
        Modal::EditEvent(id) => {
            let id = id.clone();
            handle_key_event_form(app, key, Some(&id))?;
        }
        Modal::DeleteConfirm(id) => {
            let id = id.clone();
            match key {
                KeyCode::Enter => app.delete_event(&id)?,
                KeyCode::Esc | KeyCode::Char('n') => app.modal = Modal::None,
                _ => {}
            }
        }
        Modal::Search => handle_key_search(app, key)?,
        Modal::GcalConfig => handle_key_gcal(app, key)?,
        Modal::Help => {
            match key {
                KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => app.modal = Modal::None,
                _ => {}
            }
        }
    }
    Ok(())
}

fn handle_key_normal(app: &mut App, key: KeyCode) -> Result<()> {
    use app::View;
    match key {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('?') => app.modal = Modal::Help,
        KeyCode::Tab => app.cycle_view(),
        KeyCode::Char('a') => app.open_add_form(),
        KeyCode::Char('e') => app.open_edit_form(),
        KeyCode::Char('d') => app.open_delete_confirm(),
        KeyCode::Char('/') => {
            app.search_query.clear();
            app.search_results.clear();
            app.modal = Modal::Search;
        }
        KeyCode::Char('g') => app.modal = Modal::GcalConfig,
        KeyCode::Left | KeyCode::Char('h') => match app.view {
            View::Month | View::Week | View::Day => app.move_day(-1),
        },
        KeyCode::Right | KeyCode::Char('l') => match app.view {
            View::Month | View::Week | View::Day => app.move_day(1),
        },
        KeyCode::Up | KeyCode::Char('k') => match app.view {
            View::Month => app.move_week(-1),
            View::Week => app.move_day(-1),
            View::Day => {
                if app.day_scroll > 0 { app.day_scroll -= 1; }
            }
        },
        KeyCode::Down | KeyCode::Char('j') => match app.view {
            View::Month => app.move_week(1),
            View::Week => app.move_day(1),
            View::Day => app.day_scroll += 1,
        },
        _ => {}
    }
    Ok(())
}

fn handle_key_event_form(app: &mut App, key: KeyCode, edit_id: Option<&str>) -> Result<()> {
    match key {
        KeyCode::Esc => app.modal = Modal::None,
        KeyCode::Tab => app.event_form.next_field(),
        KeyCode::BackTab => app.event_form.prev_field(),
        KeyCode::Enter => {
            if edit_id.is_some() {
                let id = edit_id.unwrap().to_string();
                if let Err(e) = app.update_event_form(&id) {
                    app.status_msg = Some(format!("Save failed: {}", e));
                }
            } else if let Err(e) = app.save_event_form() {
                app.status_msg = Some(format!("Save failed: {}", e));
            }
        }
        KeyCode::Backspace => {
            app.event_form.focused_field_mut().pop();
        }
        KeyCode::Char(c) => {
            app.event_form.focused_field_mut().push(c);
        }
        _ => {}
    }
    Ok(())
}

fn handle_key_search(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Esc => {
            app.modal = Modal::None;
            app.search_query.clear();
            app.search_results.clear();
        }
        KeyCode::Enter => {
            if !app.search_results.is_empty() {
                app.jump_to_search_result();
            }
        }
        KeyCode::Up => {
            if app.search_selected > 0 { app.search_selected -= 1; }
        }
        KeyCode::Down => {
            if app.search_selected + 1 < app.search_results.len() {
                app.search_selected += 1;
            }
        }
        KeyCode::Backspace => {
            app.search_query.pop();
            app.run_search();
        }
        KeyCode::Char(c) => {
            app.search_query.push(c);
            app.run_search();
        }
        _ => {}
    }
    Ok(())
}

fn handle_key_gcal(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Esc => app.modal = Modal::None,
        KeyCode::Tab => app.gcal_form.next_field(),
        KeyCode::BackTab => app.gcal_form.prev_field(),
        KeyCode::Enter => {
            if let Err(e) = app.save_gcal_form() {
                app.gcal_form.status_msg = Some(format!("Save failed: {}", e));
            }
        }
        KeyCode::Backspace => {
            app.gcal_form.focused_field_mut().pop();
        }
        KeyCode::Char(c) => {
            app.gcal_form.focused_field_mut().push(c);
        }
        _ => {}
    }
    Ok(())
}
