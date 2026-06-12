use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};
use chrono::{Datelike, Local, NaiveDate};

use crate::app::{App, Modal, View};
use crate::calendar::{events_for_date, month_grid, month_name, short_weekday, week_days};

pub fn draw(f: &mut Frame, app: &App) {
    let size = f.size();
    let t = &app.theme;

    // Root background
    let root_block = Block::default().style(Style::default().bg(t.background));
    f.render_widget(root_block, size);

    // Main layout: header | content | footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(size);

    draw_header(f, app, chunks[0]);
    match app.view {
        View::Month => draw_month(f, app, chunks[1]),
        View::Week  => draw_week(f, app, chunks[1]),
        View::Day   => draw_day(f, app, chunks[1]),
    }
    draw_footer(f, app, chunks[3 - 2]); // chunks[1] is content, chunks[2] is footer

    // Modals on top
    match &app.modal {
        Modal::AddEvent | Modal::EditEvent(_) => draw_event_form(f, app),
        Modal::DeleteConfirm(id) => draw_delete_confirm(f, app, id),
        Modal::Search => draw_search(f, app),
        Modal::GcalConfig => draw_gcal_config(f, app),
        Modal::Help => draw_help(f, app),
        Modal::None => {}
    }
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let (year, month) = app.current_month();
    let title = format!("  tkcal  ·  {} {}  ", month_name(month), year);
    let view_label = match app.view {
        View::Month => "Month",
        View::Week  => "Week",
        View::Day   => "Day",
    };
    let right = format!("[{}]  [?] help  ", view_label);
    let w = area.width as usize;
    let pad = w.saturating_sub(title.len() + right.len());
    let header_text = format!("{}{}{}", title, " ".repeat(pad), right);
    let p = Paragraph::new(header_text)
        .style(Style::default().fg(t.text).bg(t.surface).add_modifier(Modifier::BOLD));
    f.render_widget(p, area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let keys = "[ a: add  e: edit  d: delete  /: search  g: gcal  Tab: view  q: quit  ?: help ]";
    let p = Paragraph::new(keys)
        .style(Style::default().fg(t.muted).bg(t.surface))
        .alignment(Alignment::Center);
    f.render_widget(p, area);
}

// ─── Month view ──────────────────────────────────────────────────────────────

fn draw_month(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let (year, month) = app.current_month();
    let today = app.today;
    let selected = app.selected_date;

    // Split: calendar grid top, event list bottom
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(6)])
        .split(area);

    // Day-of-week header row
    let grid_area = chunks[0];
    let cell_w = grid_area.width / 7;
    let dow_row = Rect { height: 1, ..grid_area };
    let day_names = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
    for (i, name) in day_names.iter().enumerate() {
        let x = grid_area.x + i as u16 * cell_w;
        let cell = Rect { x, y: dow_row.y, width: cell_w, height: 1 };
        let p = Paragraph::new(*name)
            .style(Style::default().fg(t.muted).bg(t.background))
            .alignment(Alignment::Center);
        f.render_widget(p, cell);
    }

    // Grid rows
    let grid = month_grid(year, month);
    let rows_area = Rect {
        y: grid_area.y + 1,
        height: grid_area.height.saturating_sub(1),
        ..grid_area
    };
    let row_h = rows_area.height / 6;

    for (idx, &date) in grid.iter().enumerate() {
        let col = (idx % 7) as u16;
        let row = (idx / 7) as u16;
        let x = rows_area.x + col * cell_w;
        let y = rows_area.y + row * row_h;
        let cell = Rect { x, y, width: cell_w, height: row_h.max(2) };

        let is_cur_month = date.month() == month as u32;
        let is_today = date == today;
        let is_selected = date == selected;

        let day_str = format!("{:2}", date.day());
        let events = events_for_date(&app.events, date);
        let dot_str = if events.is_empty() {
            "  ".to_string()
        } else if events.len() == 1 {
            " ●".to_string()
        } else {
            format!("{:>2}", "●●")
        };

        let fg = if is_today {
            t.today
        } else if !is_cur_month {
            t.muted
        } else {
            t.text
        };

        let bg = if is_selected { t.selected } else { t.background };
        let text_style = Style::default().fg(fg).bg(bg)
            .add_modifier(if is_today { Modifier::BOLD } else { Modifier::empty() });

        let num_p = Paragraph::new(day_str).style(text_style).alignment(Alignment::Right);
        let num_area = Rect { x, y, width: cell_w, height: 1 };
        f.render_widget(num_p, num_area);

        if row_h >= 2 {
            let dot_style = Style::default().fg(t.event_dot).bg(bg);
            let dot_p = Paragraph::new(dot_str).style(dot_style).alignment(Alignment::Right);
            let dot_area = Rect { x, y: y + 1, width: cell_w, height: 1 };
            f.render_widget(dot_p, dot_area);
        }
    }

    // Event list for selected day
    let event_area = chunks[1];
    let date_label = format!(
        " Events for {}, {} {} {} ",
        short_weekday(selected.weekday()),
        month_name(selected.month()),
        selected.day(),
        selected.year()
    );
    let events = events_for_date(&app.events, selected);
    let items: Vec<ListItem> = if events.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  No events today. Press 'a' to add one.",
            Style::default().fg(t.muted),
        )))]
    } else {
        events.iter().map(|e| {
            let time = e.display_time();
            let dur = format!("({}m)", e.duration_mins);
            let line = format!("  {}  {}  {}", time, e.title, dur);
            ListItem::new(Line::from(Span::styled(line, Style::default().fg(t.text))))
        }).collect()
    };

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(date_label)
            .border_style(Style::default().fg(t.surface))
            .style(Style::default().bg(t.background)));
    f.render_widget(list, event_area);
}

// ─── Week view ───────────────────────────────────────────────────────────────

fn draw_week(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let days = week_days(app.selected_date);
    let col_w = area.width / 7;

    for (i, &day) in days.iter().enumerate() {
        let x = area.x + i as u16 * col_w;
        let col_area = Rect { x, y: area.y, width: col_w, height: area.height };

        let is_today = day == app.today;
        let is_selected = day == app.selected_date;
        let bg = if is_selected { t.selected } else { t.background };

        let header_fg = if is_today { t.today } else { t.text };
        let header = format!("{} {}", short_weekday(day.weekday()), day.day());
        let header_style = Style::default().fg(header_fg).bg(bg).add_modifier(Modifier::BOLD);

        let header_area = Rect { height: 1, ..col_area };
        let ep = Paragraph::new(header).style(header_style).alignment(Alignment::Center);
        f.render_widget(ep, header_area);

        let events = events_for_date(&app.events, day);
        let items: Vec<ListItem> = if events.is_empty() {
            vec![ListItem::new(Line::from(Span::styled("·", Style::default().fg(t.muted))))]
        } else {
            events.iter().map(|e| {
                let line = format!("{} {}", e.display_time(), e.title);
                ListItem::new(Line::from(Span::styled(line, Style::default().fg(t.text))))
            }).collect()
        };

        let list_area = Rect {
            y: col_area.y + 1,
            height: col_area.height.saturating_sub(1),
            ..col_area
        };
        let list = List::new(items)
            .block(Block::default().borders(Borders::LEFT)
                .border_style(Style::default().fg(t.surface))
                .style(Style::default().bg(bg)));
        f.render_widget(list, list_area);
    }
}

// ─── Day view ────────────────────────────────────────────────────────────────

fn draw_day(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let day = app.selected_date;
    let title = format!(
        " {} {} {} {} ",
        short_weekday(day.weekday()),
        month_name(day.month()),
        day.day(),
        day.year()
    );

    let events = events_for_date(&app.events, day);
    let lines: Vec<Line> = if events.is_empty() {
        vec![Line::from(Span::styled(
            "  No events today. Press 'a' to add one.",
            Style::default().fg(t.muted),
        ))]
    } else {
        events.iter().map(|e| {
            let time = e.display_time();
            let dur = format!("({}m)", e.duration_mins);
            let note = if e.notes.is_empty() { String::new() } else { format!("  — {}", e.notes) };
            let s = format!("  {}  {}  {}{}", time, e.title, dur, note);
            Line::from(Span::styled(s, Style::default().fg(t.text)))
        }).collect()
    };

    let total = lines.len() as u16;
    let scroll = app.day_scroll as u16;
    let p = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title(title)
            .border_style(Style::default().fg(t.surface))
            .style(Style::default().bg(t.background)))
        .scroll((scroll, 0))
        .wrap(Wrap { trim: false });
    f.render_widget(p, area);
    let _ = total;
}

// ─── Event form modal ─────────────────────────────────────────────────────────

fn draw_event_form(f: &mut Frame, app: &App) {
    let t = &app.theme;
    let area = centered_rect(60, 22, f.size());
    f.render_widget(Clear, area);

    let title = match &app.modal {
        Modal::AddEvent => " Add Event ",
        Modal::EditEvent(_) => " Edit Event ",
        _ => "",
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(t.selected))
        .style(Style::default().bg(t.surface));
    f.render_widget(block, area);

    let inner = inner_rect(area, 1);
    let fields = [
        ("Title", &app.event_form.title),
        ("Date (YYYY-MM-DD)", &app.event_form.date),
        ("Time (HH:MM, 24hr)", &app.event_form.time),
        ("Duration (mins)", &app.event_form.duration),
        ("Notes", &app.event_form.notes),
    ];

    let row_h = 3u16;
    for (i, (label, value)) in fields.iter().enumerate() {
        let y = inner.y + i as u16 * row_h;
        if y + row_h > inner.y + inner.height { break; }

        let is_focused = app.event_form.focused_field == i;
        let fg = if is_focused { t.selected } else { t.muted };
        let label_area = Rect { x: inner.x, y, width: inner.width, height: 1 };
        let input_area = Rect { x: inner.x, y: y + 1, width: inner.width, height: 1 };

        f.render_widget(Paragraph::new(*label).style(Style::default().fg(fg)), label_area);
        let cursor = if is_focused { "█" } else { "" };
        let input_text = format!("{}{}", value, cursor);
        let input_style = if is_focused {
            Style::default().fg(t.text).bg(t.background)
        } else {
            Style::default().fg(t.text).bg(t.surface)
        };
        f.render_widget(Paragraph::new(input_text).style(input_style), input_area);
    }

    let hint_y = inner.y + inner.height.saturating_sub(1);
    let hint = Paragraph::new("Enter: save   Esc: cancel   Tab: next field")
        .style(Style::default().fg(t.muted))
        .alignment(Alignment::Center);
    f.render_widget(hint, Rect { x: inner.x, y: hint_y, width: inner.width, height: 1 });
}

// ─── Delete confirm ───────────────────────────────────────────────────────────

fn draw_delete_confirm(f: &mut Frame, app: &App, _id: &str) {
    let t = &app.theme;
    let area = centered_rect(50, 7, f.size());
    f.render_widget(Clear, area);

    let date_str = app.selected_date.format("%Y-%m-%d").to_string();
    let event_title = app.events.iter()
        .find(|e| e.date == date_str)
        .map(|e| e.title.as_str())
        .unwrap_or("this event");

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Delete Event ")
        .border_style(Style::default().fg(t.accent))
        .style(Style::default().bg(t.surface));
    f.render_widget(block, area);

    let inner = inner_rect(area, 1);
    let msg = format!("Delete \"{}\"?", event_title);
    f.render_widget(
        Paragraph::new(msg).style(Style::default().fg(t.text)).alignment(Alignment::Center),
        Rect { x: inner.x, y: inner.y, width: inner.width, height: 1 },
    );
    f.render_widget(
        Paragraph::new("Enter: confirm   Esc: cancel")
            .style(Style::default().fg(t.muted))
            .alignment(Alignment::Center),
        Rect { x: inner.x, y: inner.y + 2, width: inner.width, height: 1 },
    );
}

// ─── Search ───────────────────────────────────────────────────────────────────

fn draw_search(f: &mut Frame, app: &App) {
    let t = &app.theme;
    let size = f.size();

    // Search bar at bottom
    let bar_area = Rect {
        x: 0,
        y: size.height.saturating_sub(3),
        width: size.width,
        height: 3,
    };
    f.render_widget(Clear, bar_area);

    let bar = Block::default()
        .borders(Borders::ALL)
        .title(" Search ")
        .border_style(Style::default().fg(t.selected))
        .style(Style::default().bg(t.surface));
    f.render_widget(bar, bar_area);

    let input_area = Rect {
        x: bar_area.x + 1,
        y: bar_area.y + 1,
        width: bar_area.width.saturating_sub(2),
        height: 1,
    };
    let cursor_text = format!("{}_", app.search_query);
    f.render_widget(
        Paragraph::new(cursor_text).style(Style::default().fg(t.text)),
        input_area,
    );

    // Results popup above search bar
    if !app.search_results.is_empty() {
        let result_h = (app.search_results.len() as u16 + 2).min(size.height / 2);
        let result_area = Rect {
            x: 0,
            y: bar_area.y.saturating_sub(result_h),
            width: size.width,
            height: result_h,
        };
        f.render_widget(Clear, result_area);

        let items: Vec<ListItem> = app.search_results.iter().enumerate().map(|(i, &idx)| {
            let ev = &app.events[idx];
            let line = format!("  {}  {}  {}", ev.date, ev.display_time(), ev.title);
            let style = if i == app.search_selected {
                Style::default().fg(t.background).bg(t.selected)
            } else {
                Style::default().fg(t.text)
            };
            ListItem::new(Line::from(Span::styled(line, style)))
        }).collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(" Results ")
                .border_style(Style::default().fg(t.surface))
                .style(Style::default().bg(t.background)));
        f.render_widget(list, result_area);
    }
}

// ─── GCal config ──────────────────────────────────────────────────────────────

fn draw_gcal_config(f: &mut Frame, app: &App) {
    let t = &app.theme;
    let area = centered_rect(70, 30, f.size());
    f.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Google Calendar Sync Config ")
        .border_style(Style::default().fg(t.today))
        .style(Style::default().bg(t.surface));
    f.render_widget(block, area);

    let inner = inner_rect(area, 1);
    let fields = [
        ("Google account email", &app.gcal_form.email),
        ("Calendar name (default: primary)", &app.gcal_form.calendar_name),
        ("Sync interval (minutes)", &app.gcal_form.sync_interval),
        ("Local storage path", &app.gcal_form.storage_path),
    ];

    let row_h = 3u16;
    for (i, (label, value)) in fields.iter().enumerate() {
        let y = inner.y + i as u16 * row_h;
        if y + row_h > inner.y + inner.height { break; }
        let is_focused = app.gcal_form.focused_field == i;
        let fg = if is_focused { t.selected } else { t.muted };
        f.render_widget(
            Paragraph::new(*label).style(Style::default().fg(fg)),
            Rect { x: inner.x, y, width: inner.width, height: 1 },
        );
        let cursor = if is_focused { "█" } else { "" };
        let input_text = format!("{}{}", value, cursor);
        let input_style = if is_focused {
            Style::default().fg(t.text).bg(t.background)
        } else {
            Style::default().fg(t.text).bg(t.surface)
        };
        f.render_widget(
            Paragraph::new(input_text).style(input_style),
            Rect { x: inner.x, y: y + 1, width: inner.width, height: 1 },
        );
    }

    let cmd_y = inner.y + fields.len() as u16 * row_h + 1;
    let cmds = vec![
        Line::from(Span::styled("  Setup commands (run these after saving):", Style::default().fg(t.muted))),
        Line::from(Span::styled("  sudo pacman -S vdirsyncer khal", Style::default().fg(t.today))),
        Line::from(Span::styled("  vdirsyncer discover", Style::default().fg(t.today))),
        Line::from(Span::styled("  vdirsyncer sync", Style::default().fg(t.today))),
    ];
    if let Some(ref msg) = app.gcal_form.status_msg {
        let msg_area = Rect { x: inner.x, y: cmd_y - 1, width: inner.width, height: 1 };
        f.render_widget(
            Paragraph::new(msg.as_str()).style(Style::default().fg(t.success)),
            msg_area,
        );
    }
    for (i, line) in cmds.iter().enumerate() {
        let y = cmd_y + i as u16;
        if y >= inner.y + inner.height { break; }
        f.render_widget(
            Paragraph::new(line.clone()),
            Rect { x: inner.x, y, width: inner.width, height: 1 },
        );
    }

    let hint_y = inner.y + inner.height.saturating_sub(1);
    f.render_widget(
        Paragraph::new("Enter: save   Esc: close   Tab: next field")
            .style(Style::default().fg(t.muted))
            .alignment(Alignment::Center),
        Rect { x: inner.x, y: hint_y, width: inner.width, height: 1 },
    );
}

// ─── Help overlay ─────────────────────────────────────────────────────────────

fn draw_help(f: &mut Frame, app: &App) {
    let t = &app.theme;
    let area = centered_rect(60, 28, f.size());
    f.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Help — tkcal ")
        .border_style(Style::default().fg(t.selected))
        .style(Style::default().bg(t.surface));
    f.render_widget(block, area);

    let inner = inner_rect(area, 1);
    let help_text = vec![
        ("Navigation", ""),
        ("  ← → ↑ ↓", "Move between days"),
        ("  Tab", "Cycle views: Month → Week → Day"),
        ("", ""),
        ("Events", ""),
        ("  a", "Add new event"),
        ("  e", "Edit event on selected day"),
        ("  d", "Delete event (with confirmation)"),
        ("", ""),
        ("Other", ""),
        ("  /", "Search events"),
        ("  g", "Google Calendar sync config"),
        ("  ?", "Toggle this help screen"),
        ("  q", "Quit"),
        ("", ""),
        ("Views", ""),
        ("  Month", "Full calendar grid with event dots"),
        ("  Week", "7-column view with event lists"),
        ("  Day", "Full-screen day with all events"),
    ];

    for (i, (key, desc)) in help_text.iter().enumerate() {
        let y = inner.y + i as u16;
        if y >= inner.y + inner.height { break; }
        let style = if desc.is_empty() {
            Style::default().fg(t.today).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(t.text)
        };
        let line = if desc.is_empty() {
            key.to_string()
        } else {
            format!("{:<20} {}", key, desc)
        };
        f.render_widget(
            Paragraph::new(line).style(style),
            Rect { x: inner.x, y, width: inner.width, height: 1 },
        );
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let w = r.width * percent_x / 100;
    let x = r.x + (r.width.saturating_sub(w)) / 2;
    let y = r.y + (r.height.saturating_sub(height)) / 2;
    Rect { x, y, width: w, height: height.min(r.height) }
}

fn inner_rect(r: Rect, margin: u16) -> Rect {
    Rect {
        x: r.x + margin,
        y: r.y + margin,
        width: r.width.saturating_sub(margin * 2),
        height: r.height.saturating_sub(margin * 2),
    }
}
