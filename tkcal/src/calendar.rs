use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::storage::Event;

/// Returns the first day of the month's calendar grid (Sunday-anchored).
pub fn month_grid_start(year: i32, month: u32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let days_back = first.weekday().num_days_from_sunday();
    first - Duration::days(days_back as i64)
}

/// Returns 42 days (6 rows × 7 cols) starting from month_grid_start.
pub fn month_grid(year: i32, month: u32) -> Vec<NaiveDate> {
    let start = month_grid_start(year, month);
    (0..42).map(|i| start + Duration::days(i)).collect()
}

/// Returns the 7 days of the week that contains `date` (Sun-anchored).
pub fn week_days(date: NaiveDate) -> Vec<NaiveDate> {
    let days_back = date.weekday().num_days_from_sunday();
    let start = date - Duration::days(days_back as i64);
    (0..7).map(|i| start + Duration::days(i)).collect()
}

/// Filter events for a specific date.
pub fn events_for_date<'a>(events: &'a [Event], date: NaiveDate) -> Vec<&'a Event> {
    let date_str = date.format("%Y-%m-%d").to_string();
    events.iter().filter(|e| e.date == date_str).collect()
}

/// Filter events matching a query (case-insensitive title search).
pub fn search_events<'a>(events: &'a [Event], query: &str) -> Vec<&'a Event> {
    let q = query.to_lowercase();
    events.iter().filter(|e| e.title.to_lowercase().contains(&q)).collect()
}

pub fn short_weekday(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Sun => "Su",
        Weekday::Mon => "Mo",
        Weekday::Tue => "Tu",
        Weekday::Wed => "We",
        Weekday::Thu => "Th",
        Weekday::Fri => "Fr",
        Weekday::Sat => "Sa",
    }
}

pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January", 2 => "February", 3 => "March", 4 => "April",
        5 => "May", 6 => "June", 7 => "July", 8 => "August",
        9 => "September", 10 => "October", 11 => "November", 12 => "December",
        _ => "Unknown",
    }
}
