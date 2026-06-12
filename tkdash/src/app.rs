use std::time::{Duration, Instant};

use crate::panels::{notes::NotesPanel, system::SystemPanel, tasks::TasksPanel, today::TodayPanel};
use crate::theme::Theme;

const REFRESH_INTERVAL: Duration = Duration::from_secs(30);
const SYSTEM_REFRESH_INTERVAL: Duration = Duration::from_secs(5);

pub struct App {
    pub theme: Theme,
    pub today: TodayPanel,
    pub tasks: TasksPanel,
    pub notes: NotesPanel,
    pub system: SystemPanel,
    pub should_quit: bool,
    pub show_help: bool,
    last_full_refresh: Instant,
    last_system_refresh: Instant,
}

impl App {
    pub fn new(theme: Theme) -> Self {
        let mut app = Self {
            theme,
            today: TodayPanel { events: Vec::new(), error: None },
            tasks: TasksPanel { tasks: Vec::new(), total: 0, done_today: 0, error: None },
            notes: NotesPanel { lines: Vec::new(), last_modified: None, error: None },
            system: SystemPanel::default(),
            should_quit: false,
            show_help: false,
            last_full_refresh: Instant::now(),
            last_system_refresh: Instant::now(),
        };
        app.refresh_all();
        app
    }

    pub fn refresh_all(&mut self) {
        self.today = crate::panels::today::load();
        self.tasks = crate::panels::tasks::load();
        self.notes = crate::panels::notes::load();
        self.system = crate::panels::system::load();
        self.last_full_refresh = Instant::now();
        self.last_system_refresh = Instant::now();
    }

    pub fn refresh_system(&mut self) {
        self.system = crate::panels::system::load();
        self.last_system_refresh = Instant::now();
    }

    pub fn tick(&mut self) {
        if self.last_system_refresh.elapsed() >= SYSTEM_REFRESH_INTERVAL {
            self.refresh_system();
        }
        if self.last_full_refresh.elapsed() >= REFRESH_INTERVAL {
            self.refresh_all();
        }
    }
}
