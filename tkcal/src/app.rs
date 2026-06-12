use anyhow::Result;
use chrono::{Datelike, Local, NaiveDate};

use crate::gcal::{load_gcal_config, save_gcal_config, GcalConfig};
use crate::storage::{load_events, save_events, Event};
use crate::theme::{load_theme, Theme};

#[derive(Debug, Clone, PartialEq)]
pub enum View {
    Month,
    Week,
    Day,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    None,
    AddEvent,
    EditEvent(String), // event id
    DeleteConfirm(String),
    Search,
    GcalConfig,
    Help,
}

#[derive(Debug, Clone, Default)]
pub struct EventForm {
    pub title: String,
    pub date: String,
    pub time: String,
    pub duration: String,
    pub notes: String,
    pub focused_field: usize,
}

impl EventForm {
    pub fn new_for_date(date: NaiveDate) -> Self {
        Self {
            title: String::new(),
            date: date.format("%Y-%m-%d").to_string(),
            time: String::new(),
            duration: "60".to_string(),
            notes: String::new(),
            focused_field: 0,
        }
    }

    pub fn from_event(event: &Event) -> Self {
        Self {
            title: event.title.clone(),
            date: event.date.clone(),
            time: event.time.clone().unwrap_or_default(),
            duration: event.duration_mins.to_string(),
            notes: event.notes.clone(),
            focused_field: 0,
        }
    }

    pub fn focused_field_mut(&mut self) -> &mut String {
        match self.focused_field {
            0 => &mut self.title,
            1 => &mut self.date,
            2 => &mut self.time,
            3 => &mut self.duration,
            4 => &mut self.notes,
            _ => &mut self.title,
        }
    }

    pub fn next_field(&mut self) {
        self.focused_field = (self.focused_field + 1) % 5;
    }

    pub fn prev_field(&mut self) {
        if self.focused_field == 0 {
            self.focused_field = 4;
        } else {
            self.focused_field -= 1;
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GcalForm {
    pub email: String,
    pub calendar_name: String,
    pub sync_interval: String,
    pub storage_path: String,
    pub focused_field: usize,
    pub status_msg: Option<String>,
}

impl GcalForm {
    pub fn from_config(cfg: &GcalConfig) -> Self {
        Self {
            email: cfg.email.clone(),
            calendar_name: cfg.calendar_name.clone(),
            sync_interval: cfg.sync_interval_mins.to_string(),
            storage_path: cfg.storage_path.clone(),
            focused_field: 0,
            status_msg: None,
        }
    }

    pub fn focused_field_mut(&mut self) -> &mut String {
        match self.focused_field {
            0 => &mut self.email,
            1 => &mut self.calendar_name,
            2 => &mut self.sync_interval,
            3 => &mut self.storage_path,
            _ => &mut self.email,
        }
    }

    pub fn next_field(&mut self) {
        self.focused_field = (self.focused_field + 1) % 4;
    }

    pub fn prev_field(&mut self) {
        if self.focused_field == 0 {
            self.focused_field = 3;
        } else {
            self.focused_field -= 1;
        }
    }
}

pub struct App {
    pub view: View,
    pub modal: Modal,
    pub selected_date: NaiveDate,
    pub today: NaiveDate,
    pub events: Vec<Event>,
    pub theme: Theme,
    pub event_form: EventForm,
    pub gcal_form: GcalForm,
    pub gcal_config: GcalConfig,
    pub search_query: String,
    pub search_results: Vec<usize>, // indices into events
    pub search_selected: usize,
    pub day_scroll: usize,
    pub status_msg: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        let today = Local::now().date_naive();
        let events = load_events().unwrap_or_else(|_| Vec::new());
        let theme = load_theme().unwrap_or_default();
        let gcal_config = load_gcal_config().unwrap_or_default();
        let gcal_form = GcalForm::from_config(&gcal_config);
        Ok(Self {
            view: View::Month,
            modal: Modal::None,
            selected_date: today,
            today,
            events,
            theme,
            event_form: EventForm::new_for_date(today),
            gcal_form,
            gcal_config,
            search_query: String::new(),
            search_results: Vec::new(),
            search_selected: 0,
            day_scroll: 0,
            status_msg: None,
            should_quit: false,
        })
    }

    pub fn cycle_view(&mut self) {
        self.view = match self.view {
            View::Month => View::Week,
            View::Week => View::Day,
            View::Day => View::Month,
        };
        self.day_scroll = 0;
    }

    pub fn move_day(&mut self, delta: i64) {
        if let Some(new) = self.selected_date.checked_add_signed(chrono::Duration::days(delta)) {
            self.selected_date = new;
            self.day_scroll = 0;
        }
    }

    pub fn move_week(&mut self, delta: i64) {
        self.move_day(delta * 7);
    }

    pub fn open_add_form(&mut self) {
        self.event_form = EventForm::new_for_date(self.selected_date);
        self.modal = Modal::AddEvent;
    }

    pub fn open_edit_form(&mut self) {
        let date_str = self.selected_date.format("%Y-%m-%d").to_string();
        let ev = self.events.iter().find(|e| e.date == date_str).cloned();
        if let Some(ev) = ev {
            self.event_form = EventForm::from_event(&ev);
            self.modal = Modal::EditEvent(ev.id.clone());
        }
    }

    pub fn open_delete_confirm(&mut self) {
        let date_str = self.selected_date.format("%Y-%m-%d").to_string();
        if let Some(ev) = self.events.iter().find(|e| e.date == date_str) {
            self.modal = Modal::DeleteConfirm(ev.id.clone());
        }
    }

    pub fn save_event_form(&mut self) -> Result<()> {
        let form = &self.event_form;
        let time = if form.time.trim().is_empty() { None } else { Some(form.time.trim().to_string()) };
        let duration = form.duration.trim().parse::<u32>().unwrap_or(60);
        let event = Event::new(
            form.title.trim().to_string(),
            form.date.trim().to_string(),
            time,
            duration,
            form.notes.trim().to_string(),
        );
        self.events.push(event);
        self.events.sort_by(|a, b| {
            let da = format!("{}{}", a.date, a.time.as_deref().unwrap_or(""));
            let db = format!("{}{}", b.date, b.time.as_deref().unwrap_or(""));
            da.cmp(&db)
        });
        save_events(&self.events)?;
        self.modal = Modal::None;
        Ok(())
    }

    pub fn update_event_form(&mut self, id: &str) -> Result<()> {
        let form = &self.event_form;
        let time = if form.time.trim().is_empty() { None } else { Some(form.time.trim().to_string()) };
        let duration = form.duration.trim().parse::<u32>().unwrap_or(60);
        if let Some(ev) = self.events.iter_mut().find(|e| e.id == id) {
            ev.title = form.title.trim().to_string();
            ev.date = form.date.trim().to_string();
            ev.time = time;
            ev.duration_mins = duration;
            ev.notes = form.notes.trim().to_string();
        }
        self.events.sort_by(|a, b| {
            let da = format!("{}{}", a.date, a.time.as_deref().unwrap_or(""));
            let db = format!("{}{}", b.date, b.time.as_deref().unwrap_or(""));
            da.cmp(&db)
        });
        save_events(&self.events)?;
        self.modal = Modal::None;
        Ok(())
    }

    pub fn delete_event(&mut self, id: &str) -> Result<()> {
        self.events.retain(|e| e.id != id);
        save_events(&self.events)?;
        self.modal = Modal::None;
        Ok(())
    }

    pub fn run_search(&mut self) {
        let q = self.search_query.to_lowercase();
        self.search_results = self.events.iter().enumerate()
            .filter(|(_, e)| e.title.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        self.search_selected = 0;
    }

    pub fn jump_to_search_result(&mut self) {
        if let Some(&idx) = self.search_results.get(self.search_selected) {
            if let Some(ev) = self.events.get(idx) {
                if let Some(d) = NaiveDate::parse_from_str(&ev.date, "%Y-%m-%d").ok() {
                    self.selected_date = d;
                }
            }
        }
        self.modal = Modal::None;
    }

    pub fn save_gcal_form(&mut self) -> Result<()> {
        let interval = self.gcal_form.sync_interval.trim().parse::<u32>().unwrap_or(30);
        self.gcal_config.email = self.gcal_form.email.trim().to_string();
        self.gcal_config.calendar_name = self.gcal_form.calendar_name.trim().to_string();
        self.gcal_config.sync_interval_mins = interval;
        self.gcal_config.storage_path = self.gcal_form.storage_path.trim().to_string();
        save_gcal_config(&self.gcal_config)?;
        self.gcal_form.status_msg = Some("Config saved!".to_string());
        Ok(())
    }

    pub fn current_month(&self) -> (i32, u32) {
        (self.selected_date.year(), self.selected_date.month())
    }
}
