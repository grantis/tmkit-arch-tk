use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, AppMode, Pane};
use crate::notes::Note;
use crate::theme::Theme;

pub fn render(f: &mut Frame, app: &App) {
    let area = f.size();
    let theme = &app.theme;

    // Background
    f.render_widget(
        Block::default().style(Style::default().bg(theme.background())),
        area,
    );

    // Split: main area + footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(area);

    let main_area = chunks[0];
    let footer_area = chunks[1];

    match app.mode {
        AppMode::Search => render_search(f, app, main_area),
        AppMode::Help => {
            render_three_pane(f, app, main_area);
            render_help_overlay(f, app, area);
        }
        AppMode::NewNote | AppMode::RenameNote | AppMode::TagFilter => {
            render_three_pane(f, app, main_area);
            render_input_overlay(f, app, area);
        }
        AppMode::DeleteConfirm => {
            render_three_pane(f, app, main_area);
            render_delete_confirm(f, app, area);
        }
        _ => render_three_pane(f, app, main_area),
    }

    render_footer(f, app, footer_area);
}

fn render_three_pane(f: &mut Frame, app: &App, area: Rect) {
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(22),
            Constraint::Percentage(55),
            Constraint::Percentage(23),
        ])
        .split(area);

    render_note_list(f, app, panes[0]);
    render_preview(f, app, panes[1]);
    render_backlinks(f, app, panes[2]);
}

fn border_style(active: bool, theme: &Theme) -> Style {
    if active {
        Style::default().fg(theme.active_border())
    } else {
        Style::default().fg(theme.inactive_border())
    }
}

fn render_note_list(f: &mut Frame, app: &App, area: Rect) {
    let active = app.focused_pane == Pane::List;
    let theme = &app.theme;
    let notes = app.visible_notes();

    let title = match &app.tag_filter {
        Some(tag) => format!(" Notes [#{}] ", tag),
        None => " Notes ".to_string(),
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style(active, theme));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if notes.is_empty() {
        let empty = Paragraph::new("No notes yet.\nPress 'n' to create\nyour first note,\nor 'd' for today.")
            .style(Style::default().fg(theme.muted()))
            .wrap(Wrap { trim: true });
        f.render_widget(empty, inner);
        return;
    }

    let items: Vec<ListItem> = notes
        .iter()
        .enumerate()
        .map(|(i, note)| {
            let is_selected = i == app.selected;
            let is_daily = note.is_daily();

            let title_span = if is_daily {
                Span::styled(
                    note.title.clone(),
                    Style::default().fg(theme.daily_indicator()),
                )
            } else {
                Span::styled(
                    note.title.clone(),
                    Style::default().fg(if is_selected {
                        theme.active_border()
                    } else {
                        theme.text()
                    }),
                )
            };

            let tag_spans: Vec<Span> = note
                .tags
                .iter()
                .take(2)
                .map(|t| {
                    Span::styled(
                        format!(" #{}", t),
                        Style::default().fg(theme.tag()),
                    )
                })
                .collect();

            let mut line_spans = vec![title_span];
            line_spans.extend(tag_spans);

            let line = Line::from(line_spans);

            if is_selected && active {
                ListItem::new(line).style(Style::default().bg(theme.selected_bg()))
            } else {
                ListItem::new(line)
            }
        })
        .collect();

    let list = List::new(items);
    let mut state = ListState::default();
    state.select(Some(app.selected));
    f.render_stateful_widget(list, inner, &mut state);
}

fn render_preview(f: &mut Frame, app: &App, area: Rect) {
    let active = app.focused_pane == Pane::Preview;
    let theme = &app.theme;

    let title = app
        .current_note()
        .map(|n| format!(" {} ", n.title))
        .unwrap_or_else(|| " Preview ".to_string());

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style(active, theme));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if app.index.notes.is_empty() {
        return;
    }

    let content = app.current_note_content();
    if content.is_empty() {
        return;
    }

    let lines: Vec<Line> = content
        .lines()
        .map(|line| render_markdown_line(line, theme))
        .collect();

    let para = Paragraph::new(Text::from(lines))
        .scroll((app.preview_scroll as u16, 0))
        .wrap(Wrap { trim: false });

    f.render_widget(para, inner);
}

fn render_markdown_line<'a>(line: &'a str, theme: &Theme) -> Line<'a> {
    // Headings
    if line.starts_with("# ") {
        return Line::from(Span::styled(
            line.to_string(),
            Style::default()
                .fg(theme.heading())
                .add_modifier(Modifier::BOLD),
        ));
    }
    if line.starts_with("## ") || line.starts_with("### ") {
        return Line::from(Span::styled(
            line.to_string(),
            Style::default().fg(theme.heading()),
        ));
    }

    // Parse inline [[links]] and #tags
    let mut spans: Vec<Span> = Vec::new();
    let mut remaining = line;
    let text_color = theme.text();
    let link_color = theme.link();
    let tag_color = theme.tag();

    loop {
        // Find next [[  or  #
        let link_pos = remaining.find("[[");
        let tag_pos = remaining
            .char_indices()
            .find(|(i, c)| {
                *c == '#'
                    && remaining[..*i]
                        .chars()
                        .last()
                        .map(|p| p == ' ' || *i == 0)
                        .unwrap_or(true)
            })
            .map(|(i, _)| i);

        match (link_pos, tag_pos) {
            (None, None) => {
                if !remaining.is_empty() {
                    spans.push(Span::styled(remaining.to_string(), Style::default().fg(text_color)));
                }
                break;
            }
            (Some(lp), tp) if tp.map(|t| lp < t).unwrap_or(true) => {
                // Link comes first
                if lp > 0 {
                    spans.push(Span::styled(
                        remaining[..lp].to_string(),
                        Style::default().fg(text_color),
                    ));
                }
                let after = &remaining[lp + 2..];
                if let Some(end) = after.find("]]") {
                    let target = &after[..end];
                    spans.push(Span::styled(
                        format!("[[{}]]", target),
                        Style::default().fg(link_color).add_modifier(Modifier::UNDERLINED),
                    ));
                    remaining = &after[end + 2..];
                } else {
                    spans.push(Span::styled(remaining.to_string(), Style::default().fg(text_color)));
                    break;
                }
            }
            (_, Some(tp)) => {
                // Tag comes first
                if tp > 0 {
                    spans.push(Span::styled(
                        remaining[..tp].to_string(),
                        Style::default().fg(text_color),
                    ));
                }
                let tag_part = &remaining[tp..];
                let end = tag_part
                    .char_indices()
                    .skip(1)
                    .find(|(_, c)| !c.is_alphanumeric() && *c != '_' && *c != '-')
                    .map(|(i, _)| i)
                    .unwrap_or(tag_part.len());
                spans.push(Span::styled(
                    tag_part[..end].to_string(),
                    Style::default().fg(tag_color),
                ));
                remaining = &tag_part[end..];
            }
            _ => unreachable!(),
        }
    }

    Line::from(spans)
}

fn render_backlinks(f: &mut Frame, app: &App, area: Rect) {
    let active = app.focused_pane == Pane::Backlinks;
    let theme = &app.theme;

    let block = Block::default()
        .title(" Backlinks ")
        .borders(Borders::ALL)
        .border_style(border_style(active, theme));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let note = match app.current_note() {
        Some(n) => n,
        None => return,
    };

    let backlinks = app.current_backlinks();
    let tags = &note.tags;

    let mut lines: Vec<Line> = Vec::new();

    if backlinks.is_empty() {
        lines.push(Line::from(Span::styled(
            "No backlinks yet",
            Style::default().fg(theme.muted()),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "Notes linking here:",
            Style::default().fg(theme.muted()),
        )));
        lines.push(Line::default());
        for bl in &backlinks {
            lines.push(Line::from(Span::styled(
                format!("> {}", bl.title),
                Style::default().fg(theme.link()),
            )));
        }
    }

    if !tags.is_empty() {
        lines.push(Line::default());
        lines.push(Line::from(Span::styled(
            "Tags:",
            Style::default().fg(theme.muted()),
        )));
        lines.push(Line::default());
        for tag in tags {
            lines.push(Line::from(Span::styled(
                format!("#{}", tag),
                Style::default().fg(theme.tag()),
            )));
        }
    }

    let para = Paragraph::new(Text::from(lines)).wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}

fn render_search(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(1)])
        .split(area);

    // Search input
    let input_block = Block::default()
        .title(" Search ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.active_border()));

    let input_text = Paragraph::new(format!("{}_", app.search_query))
        .block(input_block)
        .style(Style::default().fg(theme.text()));
    f.render_widget(input_text, chunks[0]);

    // Results
    let results_block = Block::default()
        .title(format!(" Results ({}) ", app.search_results.len()))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.inactive_border()));

    let inner = results_block.inner(chunks[1]);
    f.render_widget(results_block, chunks[1]);

    if app.search_results.is_empty() && !app.search_query.is_empty() {
        let empty = Paragraph::new("No results found.")
            .style(Style::default().fg(theme.muted()));
        f.render_widget(empty, inner);
        return;
    }

    let items: Vec<ListItem> = app
        .search_results
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let is_selected = i == app.search_selected;
            let title_span = Span::styled(
                r.title.clone(),
                Style::default()
                    .fg(if is_selected {
                        theme.active_border()
                    } else {
                        theme.text()
                    })
                    .add_modifier(if is_selected { Modifier::BOLD } else { Modifier::empty() }),
            );
            let preview_span = Span::styled(
                format!("  {}", truncate(&r.matching_line, 60)),
                Style::default().fg(theme.muted()),
            );
            let line = Line::from(vec![title_span, preview_span]);
            if is_selected {
                ListItem::new(line).style(Style::default().bg(theme.selected_bg()))
            } else {
                ListItem::new(line)
            }
        })
        .collect();

    let list = List::new(items);
    let mut state = ListState::default();
    state.select(Some(app.search_selected));
    f.render_stateful_widget(list, inner, &mut state);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let text = match app.mode {
        AppMode::Search => " Esc:cancel  Enter:open  ↑↓:navigate ",
        AppMode::NewNote => " Enter:create  Esc:cancel ",
        AppMode::RenameNote => " Enter:rename  Esc:cancel ",
        AppMode::TagFilter => " Enter:filter  Esc:cancel ",
        AppMode::DeleteConfirm => " y:confirm delete  any:cancel ",
        AppMode::Help => " Any key to close help ",
        AppMode::Normal => " n:new  d:daily  e:edit  r:rename  D:delete  /:search  t:tag  l:link  b:back  Tab:pane  ?:help  q:quit ",
    };

    let status = app.status_message.as_deref().unwrap_or("");

    let footer_text = if status.is_empty() {
        text.to_string()
    } else {
        format!("{} | {}", status, text)
    };

    let para = Paragraph::new(footer_text)
        .style(Style::default().fg(theme.muted()).bg(theme.surface()))
        .alignment(Alignment::Left);
    f.render_widget(para, area);
}

fn render_input_overlay(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let (title, placeholder) = match app.mode {
        AppMode::NewNote => (" New note title: ", "e.g. My Ideas"),
        AppMode::RenameNote => (" Rename note: ", ""),
        AppMode::TagFilter => (" Filter by tag: ", "e.g. work"),
        _ => ("", ""),
    };

    let overlay = centered_rect(50, 5, area);
    f.render_widget(Clear, overlay);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.active_border()))
        .style(Style::default().bg(theme.surface()));

    let display = if app.input_buffer.is_empty() {
        Span::styled(
            format!("{}_", placeholder),
            Style::default().fg(theme.muted()),
        )
    } else {
        Span::styled(
            format!("{}_", app.input_buffer),
            Style::default().fg(theme.text()),
        )
    };

    let para = Paragraph::new(Line::from(display)).block(block);
    f.render_widget(para, overlay);
}

fn render_delete_confirm(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let note_title = app
        .current_note()
        .map(|n| n.title.clone())
        .unwrap_or_default();

    let overlay = centered_rect(50, 5, area);
    f.render_widget(Clear, overlay);

    let msg = format!("Delete '{}'? (y/n)", note_title);

    let block = Block::default()
        .title(" Confirm Delete ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.active_border()))
        .style(Style::default().bg(theme.surface()));

    let para = Paragraph::new(msg)
        .block(block)
        .style(Style::default().fg(theme.text()));
    f.render_widget(para, overlay);
}

fn render_help_overlay(f: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let overlay = centered_rect(60, 24, area);
    f.render_widget(Clear, overlay);

    let help_text = vec![
        Line::from(Span::styled("Keyboard shortcuts", Style::default().fg(theme.heading()).add_modifier(Modifier::BOLD))),
        Line::default(),
        help_line("n", "New note (prompts for title)", theme),
        help_line("d", "Open / create today's daily note", theme),
        help_line("e / Enter", "Edit note in $EDITOR", theme),
        help_line("r", "Rename selected note", theme),
        help_line("D", "Delete selected note (confirm)", theme),
        Line::default(),
        help_line("/", "Open search", theme),
        help_line("t", "Filter by tag", theme),
        help_line("T", "Clear tag filter", theme),
        Line::default(),
        help_line("l", "Follow [[link]] on current preview line", theme),
        help_line("b", "Go back (link history)", theme),
        Line::default(),
        help_line("Tab", "Cycle pane focus: list → preview → backlinks", theme),
        help_line("j / ↓", "Move down", theme),
        help_line("k / ↑", "Move up", theme),
        Line::default(),
        help_line("q", "Quit", theme),
        help_line("?", "Show / close this help", theme),
    ];

    let block = Block::default()
        .title(" Help ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.active_border()))
        .style(Style::default().bg(theme.surface()));

    let para = Paragraph::new(Text::from(help_text))
        .block(block)
        .wrap(Wrap { trim: false });
    f.render_widget(para, overlay);
}

fn help_line<'a>(key: &'a str, desc: &'a str, theme: &Theme) -> Line<'a> {
    Line::from(vec![
        Span::styled(
            format!("{:18}", key),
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
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}
