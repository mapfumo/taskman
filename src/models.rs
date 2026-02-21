use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Weekday};
use rusqlite::{params, Connection, Result as SqliteResult};
use std::fmt;

pub const DATE_FORMAT: &str = "%d-%m-%Y";
pub const DATETIME_FORMAT: &str = "%d-%m-%Y %H:%M";

/// Parse smart date strings like "today", "tomorrow", "+3", "fri", "eom"
pub fn parse_smart_date(input: &str) -> Option<NaiveDate> {
    let input = input.trim().to_lowercase();
    let today = Local::now().date_naive();

    // Exact matches
    match input.as_str() {
        "today" | "t" => return Some(today),
        "tomorrow" | "tmrw" | "tmr" => return Some(today + Duration::days(1)),
        "yesterday" => return Some(today - Duration::days(1)),
        _ => {}
    }

    // +N days (only accept digits after +, not another sign)
    if input.starts_with('+') && input.len() > 1 {
        let rest = &input[1..];
        // Ensure rest is all digits (no leading + or -)
        if rest.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(days) = rest.parse::<i64>() {
                return Some(today + Duration::days(days));
            }
        }
    }

    // Day of week (next occurrence)
    let target_weekday = match input.as_str() {
        "mon" | "monday" => Some(Weekday::Mon),
        "tue" | "tues" | "tuesday" => Some(Weekday::Tue),
        "wed" | "weds" | "wednesday" => Some(Weekday::Wed),
        "thu" | "thurs" | "thursday" => Some(Weekday::Thu),
        "fri" | "friday" => Some(Weekday::Fri),
        "sat" | "saturday" => Some(Weekday::Sat),
        "sun" | "sunday" => Some(Weekday::Sun),
        _ => None,
    };

    if let Some(target) = target_weekday {
        let today_weekday = today.weekday();
        let days_until = (target.num_days_from_monday() as i64
            - today_weekday.num_days_from_monday() as i64
            + 7)
            % 7;
        let days_until = if days_until == 0 { 7 } else { days_until };
        return Some(today + Duration::days(days_until));
    }

    // End of month
    if input == "eom" || input == "monthend" {
        let next_month = if today.month() == 12 {
            NaiveDate::from_ymd_opt(today.year() + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(today.year(), today.month() + 1, 1)
        };
        return next_month.map(|d| d - Duration::days(1));
    }

    // Try standard DD-MM-YYYY format
    NaiveDate::parse_from_str(&input, DATE_FORMAT).ok()
}

/// Format date relatively (Today, Tomorrow, In 5 days, etc.)
pub fn format_relative_date(date: NaiveDate) -> String {
    let today = Local::now().date_naive();
    let diff = date.signed_duration_since(today).num_days();

    match diff {
        0 => "Today".to_string(),
        1 => "Tomorrow".to_string(),
        -1 => "Yesterday".to_string(),
        d if d < -1 => format!("{} days ago", d.abs()),
        d if d > 1 && d <= 7 => format!("In {} days", d),
        d if d > 7 && d <= 14 => "Next week".to_string(),
        _ => date.format(DATE_FORMAT).to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "low" => Some(Priority::Low),
            "medium" => Some(Priority::Medium),
            "high" => Some(Priority::High),
            _ => None,
        }
    }

    pub fn color(&self) -> ratatui::style::Color {
        match self {
            Priority::Low => ratatui::style::Color::Gray,
            Priority::Medium => ratatui::style::Color::Yellow,
            Priority::High => ratatui::style::Color::Red,
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Todo,
    Done,
    Blocked,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Todo => "todo",
            TaskStatus::Done => "done",
            TaskStatus::Blocked => "blocked",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "todo" => Some(TaskStatus::Todo),
            "done" => Some(TaskStatus::Done),
            "blocked" => Some(TaskStatus::Blocked),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Category {
    pub id: i64,
    pub name: String,
    #[allow(dead_code)]
    pub position: i32,
}

impl Category {
    pub fn create_defaults(conn: &Connection) -> SqliteResult<()> {
        let defaults = vec!["General", "Work", "Urgent"];
        for (pos, name) in defaults.iter().enumerate() {
            conn.execute(
                "INSERT OR IGNORE INTO categories (name, position) VALUES (?1, ?2)",
                params![name, pos as i32],
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub category_id: i64,
    pub priority: Priority,
    pub due_date: Option<NaiveDate>,
    pub status: TaskStatus,
    pub blocked_by_task_id: Option<i64>,
    pub created_at: DateTime<Local>,
    pub completed_at: Option<DateTime<Local>>,
}

impl Task {
    pub fn is_overdue(&self) -> bool {
        match self.due_date {
            Some(due) => {
                let today = Local::now().date_naive();
                due < today && self.status != TaskStatus::Done
            }
            None => false,
        }
    }

    #[allow(dead_code)]
    pub fn is_due_within_24h(&self) -> bool {
        match self.due_date {
            Some(due) => {
                let now = Local::now();
                let due_datetime = due.and_hms_opt(23, 59, 59).unwrap();
                let duration = due_datetime.signed_duration_since(now.naive_local());
                duration.num_hours() <= 24 && self.status != TaskStatus::Done
            }
            None => false,
        }
    }

    pub fn format_due_date(&self) -> String {
        match self.due_date {
            Some(d) => format_relative_date(d),
            None => "-".to_string(),
        }
    }

    pub fn format_due_date_absolute(&self) -> String {
        match self.due_date {
            Some(d) => d.format(DATE_FORMAT).to_string(),
            None => "-".to_string(),
        }
    }

    pub fn format_created_at(&self) -> String {
        self.created_at.format(DATETIME_FORMAT).to_string()
    }
}
