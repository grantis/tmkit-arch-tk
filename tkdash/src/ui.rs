use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
use chrono::Local;

use crate::app::App;
use crate::panels::tasks::Priority;
use crate::theme::Theme;

pub fn render(f: &mut Frame, app: &App) {
    let area = f.size();
    let theme = &app.theme;

    // Fill background
    f.render_widget(
        Block::default().style(Style::default().bg(theme.background())),
        area,
    );

    // Outer layout: header + body + footer
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // header
            Constraint::Min(4),    // body (two rows of panels)
            Constraint::Length(1), // footer
        ])
        .split(area);

    render_header(f, app, rows[0]);
    render_body(f, app, rows[1]);
    render_footer(f, app, rows[2]);

    if app.show_help {
        render_help(f, app, area);
    }
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let now = Local::now();
    let date_str = now.format("%A, %B %-d %Y  %H:%M").to_string();

    let line = Line::from(vec![
        Span::styled(
            format!("  {}", date_str),
            Style::default().fg(theme.datetime()),
        ),
        Span::styled(
            format!("{:>width$}", "tkkit v1.0  ", width = area.width as usize - date_str.len() - 2),
            Style::default().fg(theme.muted()),
        ),
    ]);

    f.render_widget(
        Paragraph::new(line).style(Style::default().bg(theme.surface())),
        area,
    );
}

fn render_body(f: &mut Frame, app: &App, area: Rect) {
    // Two rows of panels
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    // Top row: Today | Tasks
    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(rows[0]);

    // Bottom row: Notes | System
    let bottom = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(rows[1]);

    render_today_panel(f, app, top[0]);
    render_tasks_panel(f, app, top[1]);
    render_notes_panel(f, app, bottom[0]);
    render_system_panel(f, app, bottom[1]);
}

fn panel_block<'a>(title: &'a str, theme: &Theme) -> Block<'a> {
    Block::default()
        .title(format!("  {}  ", title))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.panel_border()))
        .style(Style::default().bg(theme.background()))
}

fn render_today_panel(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let block = panel_block("Today", theme);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(err) = &app.today.error {
        f.render_widget(
            Paragraph::new(err.as_str()).style(Style::default().fg(theme.muted())).wrap(Wrap { trim: true }),
            inner,
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    if app.today.events.is_empty() {
        lines.push(Line::from(Span::styled(
            "No events today",
            Style::default().fg(theme.muted()),
        )));
    } else {
        for ev in &app.today.events {
            let time_span = match &ev.time {
                Some(t) => Span::styled(
                    format!("{:5}  ", t),
                    Style::default().fg(if ev.is_overdue { theme.task_high() } else { theme.event_time() }),
                ),
                None => Span::styled("       ", Style::default()),
            };

            let mut title = ev.title.clone();
            if let Some(dur) = ev.duration_min {
                if dur > 0 {
                    title = format!("{} ({}m)", title, dur);
                }
            }

            let title_span = Span::styled(
                truncate(&title, inner.width.saturating_sub(8) as usize),
                Style::default().fg(if ev.is_overdue { theme.task_high() } else { theme.text() }),
            );

            lines.push(Line::from(vec![time_span, title_span]));
        }
    }

    // Keybind hint at bottom
    lines.push(Line::default());
    lines.push(Line::from(Span::styled(
        "[c] open calendar",
        Style::default().fg(theme.muted()),
    )));

    f.render_widget(Paragraph::new(Text::from(lines)), inner);
}

fn render_tasks_panel(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let block = panel_block("Tasks", theme);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(err) = &app.tasks.error {
        f.render_widget(
            Paragraph::new(err.as_str()).style(Style::default().fg(theme.muted())).wrap(Wrap { trim: true }),
            inner,
        );
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    if app.tasks.total == 0 {
        lines.push(Line::from(Span::styled(
            "No open tasks",
            Style::default().fg(theme.muted()),
        )));
    } else {
        for task in &app.tasks.tasks {
            let bullet = if task.is_overdue { "! " } else { "● " };
            let (bullet_color, pri_color, pri_label) = match task.priority {
                Priority::High => (theme.task_high(), theme.task_high(), "HIGH"),
                Priority::Med => (theme.task_med(), theme.task_med(), "MED "),
                Priority::Low => (theme.task_low(), theme.task_low(), "LOW "),
                Priority::None => (theme.text(), theme.muted(), "    "),
            };

            let proj = task
                .project
                .as_deref()
                .map(|p| format!("  {}  ", truncate(p, 10)))
                .unwrap_or_else(|| "        ".into());

            // Calculate remaining width for title
            let right_width = proj.len() + pri_label.len() + 2 + 2;
            let title_width = inner.width.saturating_sub(right_width as u16 + 2) as usize;

            lines.push(Line::from(vec![
                Span::styled(bullet, Style::default().fg(bullet_color)),
                Span::styled(
                    truncate(&task.title, title_width),
                    Style::default().fg(theme.text()),
                ),
                Span::styled(proj, Style::default().fg(theme.muted())),
                Span::styled(pri_label, Style::default().fg(pri_color)),
            ]));
        }

        let remaining = app.tasks.total.saturating_sub(app.tasks.tasks.len());
        if remaining > 0 {
            lines.push(Line::from(Span::styled(
                format!("  + {} more tasks", remaining),
                Style::default().fg(theme.muted()),
            )));
        }

        if app.tasks.done_today > 0 {
            lines.push(Line::from(Span::styled(
                format!("  {} done today", app.tasks.done_today),
                Style::default().fg(theme.task_low()),
            )));
        }
    }

    lines.push(Line::default());
    lines.push(Line::from(Span::styled(
        "[t] open tasks",
        Style::default().fg(theme.muted()),
    )));

    f.render_widget(Paragraph::new(Text::from(lines)), inner);
}

fn render_notes_panel(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let title = format!(
        "Notes{}",
        app.notes
            .last_modified
            .as_deref()
            .map(|t| format!(" ({})", t))
            .unwrap_or_default()
    );
    let block = panel_block(&title, theme);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    if let Some(err) = &app.notes.error {
        lines.push(Line::from(Span::styled(
            err.as_str(),
            Style::default().fg(theme.muted()),
        )));
    } else {
        let today_label = Local::now().format("%B %-d %Y").to_string();
        lines.push(Line::from(Span::styled(
            format!("Today: {}", today_label),
            Style::default()
                .fg(theme.header())
                .add_modifier(Modifier::BOLD),
        )));
        for line in &app.notes.lines {
            lines.push(Line::from(Span::styled(
                truncate(line, inner.width.saturating_sub(1) as usize),
                Style::default().fg(theme.note_preview()),
            )));
        }
    }

    lines.push(Line::default());
    lines.push(Line::from(Span::styled(
        "[n] open notes",
        Style::default().fg(theme.muted()),
    )));

    f.render_widget(Paragraph::new(Text::from(lines)), inner);
}

fn render_system_panel(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let block = panel_block("System", theme);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let sys = &app.system;
    let bar_width = inner.width.saturating_sub(20) as usize;
    let bar_width = bar_width.max(4);

    let mut lines: Vec<Line> = Vec::new();

    // Hostname
    lines.push(Line::from(Span::styled(
        sys.hostname.clone(),
        Style::default()
            .fg(theme.header())
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::default());

    // CPU
    lines.push(render_bar_line(
        "CPU ",
        sys.cpu_pct / 100.0,
        &format!("{:.0}%", sys.cpu_pct),
        bar_width,
        theme,
    ));

    // RAM
    lines.push(render_bar_line(
        "RAM ",
        sys.ram_pct(),
        &format!("{:.1}/{:.0}GB", sys.ram_used_gb, sys.ram_total_gb),
        bar_width,
        theme,
    ));

    // Disk
    lines.push(render_bar_line(
        "Disk",
        sys.disk_pct(),
        &format!("{:.0}/{:.0}GB", sys.disk_used_gb, sys.disk_total_gb),
        bar_width,
        theme,
    ));

    lines.push(Line::default());
    lines.push(Line::from(vec![
        Span::styled("Up   ", Style::default().fg(theme.muted())),
        Span::styled(sys.uptime_str.clone(), Style::default().fg(theme.text())),
    ]));
    lines.push(Line::from(vec![
        Span::styled("IP   ", Style::default().fg(theme.muted())),
        Span::styled(sys.ip.clone(), Style::default().fg(theme.text())),
    ]));

    f.render_widget(Paragraph::new(Text::from(lines)), inner);
}

fn render_bar_line<'a>(
    label: &'a str,
    pct: f32,
    value: &str,
    bar_width: usize,
    theme: &Theme,
) -> Line<'a> {
    let filled = ((pct.clamp(0.0, 1.0) * bar_width as f32) as usize).min(bar_width);
    let empty = bar_width - filled;
    let fill_str = "█".repeat(filled);
    let empty_str = "░".repeat(empty);

    Line::from(vec![
        Span::styled(format!("{:4} ", label), Style::default().fg(theme.muted())),
        Span::styled(fill_str, Style::default().fg(theme.bar_fill())),
        Span::styled(empty_str, Style::default().fg(theme.bar_empty())),
        Span::styled(format!("  {}", value), Style::default().fg(theme.text())),
    ])
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let text = "  [r]refresh  [c]calendar  [t]tasks  [n]notes  [s]shell  [?]help  [q]quit";
    f.render_widget(
        Paragraph::new(text).style(Style::default().fg(theme.muted()).bg(theme.surface())),
        area,
    );
}

fn render_help(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let overlay = centered_rect(55, 16, area);
    f.render_widget(Clear, overlay);

    let block = Block::default()
        .title(" Help ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.active_border()))
        .style(Style::default().bg(theme.surface()));

    let inner = block.inner(overlay);
    f.render_widget(block, overlay);

    let lines = vec![
        help_line("r", "Refresh all panels now", theme),
        help_line("c", "Open tkcal (calendar)", theme),
        help_line("t", "Open tktasks (task list)", theme),
        help_line("n", "Open tknotes (notes)", theme),
        help_line("s", "Switch to shell window (tmux)", theme),
        help_line("q", "Quit tkdash", theme),
        help_line("?", "Toggle this help", theme),
        Line::default(),
        Line::from(Span::styled(
            "Panels refresh every 30s. System every 5s.",
            Style::default().fg(theme.muted()),
        )),
        Line::default(),
        Line::from(Span::styled(
            "Press any key to close",
            Style::default().fg(theme.muted()),
        )),
    ];

    f.render_widget(Paragraph::new(Text::from(lines)), inner);
}

fn help_line<'a>(key: &'a str, desc: &'a str, theme: &Theme) -> Line<'a> {
    Line::from(vec![
        Span::styled(
            format!("{:6}", key),
            Style::default().fg(theme.active_border()),
        ),
        Span::styled(desc.to_string(), Style::default().fg(theme.text())),
    ])
}

fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let w = r.width * percent_x / 100;
    let x = r.x + (r.width - w) / 2;
    let y = r.y + (r.height.saturating_sub(height)) / 2;
    Rect::new(x, y, w, height.min(r.height))
}

fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}
