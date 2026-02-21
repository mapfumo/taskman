//! Tests for model structures and parsing functions

use chrono::{Datelike, Local, NaiveDate};
use taskman::models::*;

// ============================================================================
// Priority Tests
// ============================================================================

#[test]
fn test_priority_from_str_lowercase() {
    assert_eq!(Priority::from_str("high"), Some(Priority::High));
    assert_eq!(Priority::from_str("medium"), Some(Priority::Medium));
    assert_eq!(Priority::from_str("low"), Some(Priority::Low));
}

#[test]
fn test_priority_from_str_uppercase() {
    assert_eq!(Priority::from_str("HIGH"), Some(Priority::High));
    assert_eq!(Priority::from_str("MEDIUM"), Some(Priority::Medium));
    assert_eq!(Priority::from_str("LOW"), Some(Priority::Low));
}

#[test]
fn test_priority_from_str_mixed_case() {
    assert_eq!(Priority::from_str("High"), Some(Priority::High));
    assert_eq!(Priority::from_str("MeDiUm"), Some(Priority::Medium));
    assert_eq!(Priority::from_str("LoW"), Some(Priority::Low));
}

#[test]
fn test_priority_from_str_invalid() {
    assert_eq!(Priority::from_str("invalid"), None);
    assert_eq!(Priority::from_str(""), None);
    assert_eq!(Priority::from_str("h"), None);
    assert_eq!(Priority::from_str("urgent"), None);
}

#[test]
fn test_priority_as_str() {
    assert_eq!(Priority::High.as_str(), "High");
    assert_eq!(Priority::Medium.as_str(), "Medium");
    assert_eq!(Priority::Low.as_str(), "Low");
}

#[test]
fn test_priority_display() {
    assert_eq!(format!("{}", Priority::High), "High");
    assert_eq!(format!("{}", Priority::Medium), "Medium");
    assert_eq!(format!("{}", Priority::Low), "Low");
}

#[test]
fn test_priority_color() {
    use ratatui::style::Color;
    assert_eq!(Priority::High.color(), Color::Red);
    assert_eq!(Priority::Medium.color(), Color::Yellow);
    assert_eq!(Priority::Low.color(), Color::Gray);
}

// ============================================================================
// TaskStatus Tests
// ============================================================================

#[test]
fn test_task_status_from_str_valid() {
    assert_eq!(TaskStatus::from_str("todo"), Some(TaskStatus::Todo));
    assert_eq!(TaskStatus::from_str("done"), Some(TaskStatus::Done));
    assert_eq!(TaskStatus::from_str("blocked"), Some(TaskStatus::Blocked));
}

#[test]
fn test_task_status_from_str_invalid() {
    assert_eq!(TaskStatus::from_str("TODO"), None); // Case sensitive
    assert_eq!(TaskStatus::from_str("in_progress"), None);
    assert_eq!(TaskStatus::from_str(""), None);
}

#[test]
fn test_task_status_as_str() {
    assert_eq!(TaskStatus::Todo.as_str(), "todo");
    assert_eq!(TaskStatus::Done.as_str(), "done");
    assert_eq!(TaskStatus::Blocked.as_str(), "blocked");
}

// ============================================================================
// Task Tests - Overdue Logic
// ============================================================================

fn create_test_task(title: &str) -> Task {
    Task {
        id: 1,
        title: title.to_string(),
        description: None,
        category_id: 1,
        priority: Priority::Medium,
        due_date: None,
        status: TaskStatus::Todo,
        blocked_by_task_id: None,
        created_at: Local::now(),
        completed_at: None,
    }
}

#[test]
fn test_task_is_overdue_yesterday() {
    let today = Local::now().date_naive();
    let mut task = create_test_task("Overdue");
    task.due_date = Some(today - chrono::Duration::days(1));
    task.status = TaskStatus::Todo;

    assert!(task.is_overdue(), "Task due yesterday should be overdue");
}

#[test]
fn test_task_is_overdue_today() {
    let today = Local::now().date_naive();
    let mut task = create_test_task("Due today");
    task.due_date = Some(today);
    task.status = TaskStatus::Todo;

    assert!(!task.is_overdue(), "Task due today should NOT be overdue");
}

#[test]
fn test_task_is_overdue_tomorrow() {
    let today = Local::now().date_naive();
    let mut task = create_test_task("Due tomorrow");
    task.due_date = Some(today + chrono::Duration::days(1));
    task.status = TaskStatus::Todo;

    assert!(
        !task.is_overdue(),
        "Task due tomorrow should NOT be overdue"
    );
}

#[test]
fn test_task_is_overdue_done() {
    let today = Local::now().date_naive();
    let mut task = create_test_task("Done but late");
    task.due_date = Some(today - chrono::Duration::days(5));
    task.status = TaskStatus::Done;

    assert!(!task.is_overdue(), "Completed task should NOT be overdue");
}

#[test]
fn test_task_is_overdue_no_date() {
    let task = create_test_task("No due date");

    assert!(
        !task.is_overdue(),
        "Task with no due date should NOT be overdue"
    );
}

#[test]
fn test_task_is_overdue_blocked() {
    let today = Local::now().date_naive();
    let mut task = create_test_task("Blocked and late");
    task.due_date = Some(today - chrono::Duration::days(2));
    task.status = TaskStatus::Blocked;

    assert!(task.is_overdue(), "Blocked task past due should be overdue");
}

// ============================================================================
// Task Formatting Tests
// ============================================================================

#[test]
fn test_task_format_due_date_none() {
    let task = create_test_task("Test");
    assert_eq!(task.format_due_date(), "-");
}

#[test]
fn test_task_format_due_date_today() {
    let today = Local::now().date_naive();
    let mut task = create_test_task("Test");
    task.due_date = Some(today);

    assert_eq!(task.format_due_date(), "Today");
}

#[test]
fn test_task_format_due_date_absolute_none() {
    let task = create_test_task("Test");
    assert_eq!(task.format_due_date_absolute(), "-");
}

#[test]
fn test_task_format_due_date_absolute() {
    let date = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
    let mut task = create_test_task("Test");
    task.due_date = Some(date);

    assert_eq!(task.format_due_date_absolute(), "25-12-2026");
}

#[test]
fn test_task_format_created_at() {
    let task = create_test_task("Test");
    let formatted = task.format_created_at();

    // Should be in DD-MM-YYYY HH:MM format
    assert!(formatted.len() >= 16); // Minimum length for the format
    assert!(formatted.contains('-')); // Contains date separator
    assert!(formatted.contains(':')); // Contains time separator
}

// ============================================================================
// Smart Date Parsing Tests
// ============================================================================

#[test]
fn test_parse_smart_date_today() {
    let today = Local::now().date_naive();

    assert_eq!(parse_smart_date("today"), Some(today));
    assert_eq!(parse_smart_date("t"), Some(today));
    assert_eq!(parse_smart_date("TODAY"), Some(today));
    assert_eq!(parse_smart_date("Today"), Some(today));
    assert_eq!(parse_smart_date("  today  "), Some(today)); // With whitespace
}

#[test]
fn test_parse_smart_date_tomorrow() {
    let today = Local::now().date_naive();
    let tomorrow = today + chrono::Duration::days(1);

    assert_eq!(parse_smart_date("tomorrow"), Some(tomorrow));
    assert_eq!(parse_smart_date("tmrw"), Some(tomorrow));
    assert_eq!(parse_smart_date("tmr"), Some(tomorrow));
    assert_eq!(parse_smart_date("TOMORROW"), Some(tomorrow));
}

#[test]
fn test_parse_smart_date_yesterday() {
    let today = Local::now().date_naive();
    let yesterday = today - chrono::Duration::days(1);

    assert_eq!(parse_smart_date("yesterday"), Some(yesterday));
}

#[test]
fn test_parse_smart_date_plus_days() {
    let today = Local::now().date_naive();

    assert_eq!(
        parse_smart_date("+1"),
        Some(today + chrono::Duration::days(1))
    );
    assert_eq!(
        parse_smart_date("+3"),
        Some(today + chrono::Duration::days(3))
    );
    assert_eq!(
        parse_smart_date("+7"),
        Some(today + chrono::Duration::days(7))
    );
    assert_eq!(
        parse_smart_date("+30"),
        Some(today + chrono::Duration::days(30))
    );
    assert_eq!(parse_smart_date("+0"), Some(today));
}

#[test]
fn test_parse_smart_date_weekdays() {
    let today = Local::now().date_naive();

    // Test all weekday abbreviations return a future date
    let weekdays = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

    for day in &weekdays {
        let result = parse_smart_date(day);
        assert!(result.is_some(), "Should parse '{}'", day);

        let date = result.unwrap();
        assert!(
            date >= today,
            "'{}' should be today or future (got {})",
            day,
            date
        );
        assert!(
            date <= today + chrono::Duration::days(7),
            "'{}' should be within 7 days",
            day
        );
    }
}

#[test]
fn test_parse_smart_date_full_weekdays() {
    let full_weekdays = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ];

    for day in &full_weekdays {
        let result = parse_smart_date(day);
        assert!(result.is_some(), "Should parse '{}'", day);
    }
}

#[test]
fn test_parse_smart_date_standard_format() {
    // DD-MM-YYYY format
    assert_eq!(
        parse_smart_date("25-12-2026"),
        Some(NaiveDate::from_ymd_opt(2026, 12, 25).unwrap())
    );

    assert_eq!(
        parse_smart_date("01-01-2027"),
        Some(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap())
    );

    assert_eq!(
        parse_smart_date("31-03-2026"),
        Some(NaiveDate::from_ymd_opt(2026, 3, 31).unwrap())
    );

    assert_eq!(
        parse_smart_date("29-02-2024"), // Leap year
        Some(NaiveDate::from_ymd_opt(2024, 2, 29).unwrap())
    );
}

#[test]
fn test_parse_smart_date_invalid() {
    assert_eq!(parse_smart_date("invalid"), None);
    assert_eq!(parse_smart_date(""), None);
    assert_eq!(parse_smart_date("32-12-2026"), None); // Invalid day
    assert_eq!(parse_smart_date("not-a-date"), None);
    assert_eq!(parse_smart_date("++5"), None); // Invalid: ++5
    assert_eq!(parse_smart_date("+-5"), None); // Invalid: +-5
}

#[test]
fn test_parse_smart_date_mystery() {
    // Investigation: "12-25-2026" was returning today's date (2026-02-26)
    // This is WRONG - it should either parse as Dec 25, 2026 (if MM-DD-YYYY)
    // or fail (if DD-MM-YYYY with month=25 invalid)
    // It definitely should NOT return today!

    let result = parse_smart_date("12-25-2026");
    let today = Local::now().date_naive();

    eprintln!("Parsing '12-25-2026': {:?}", result);
    eprintln!("Today is: {:?}", today);

    // The bug: if it returns today, that's wrong
    if let Some(date) = result {
        // Check if it's returning today (which would be a bug)
        if date == today {
            panic!("BUG: '12-25-2026' should NOT parse as today's date!");
        }

        // If it parses as Dec 25, 2026 (month 12, day 25), that would mean
        // our DD-MM-YYYY parser is actually using MM-DD-YYYY format
        // which is also wrong but different
        let expected_dec_25 = NaiveDate::from_ymd_opt(2026, 12, 25);
        if Some(date) == expected_dec_25 {
            panic!(
                "BUG: Parser using MM-DD-YYYY instead of DD-MM-YYYY! Got: {}",
                date
            );
        }
    }
    // If None, that's the expected behavior for invalid month
}

#[test]
fn test_parse_smart_date_end_of_month() {
    let today = Local::now().date_naive();
    let result = parse_smart_date("eom").expect("Should parse eom");

    // EOM should be today or later
    assert!(result >= today, "EOM should be today or later");

    // Next day should be 1st of next month
    let next_day = result + chrono::Duration::days(1);
    assert_eq!(next_day.day(), 1, "Day after EOM should be 1st");
}

// ============================================================================
// Relative Date Formatting Tests
// ============================================================================

#[test]
fn test_format_relative_date_today() {
    let today = Local::now().date_naive();
    assert_eq!(format_relative_date(today), "Today");
}

#[test]
fn test_format_relative_date_tomorrow() {
    let today = Local::now().date_naive();
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(1)),
        "Tomorrow"
    );
}

#[test]
fn test_format_relative_date_yesterday() {
    let today = Local::now().date_naive();
    assert_eq!(
        format_relative_date(today - chrono::Duration::days(1)),
        "Yesterday"
    );
}

#[test]
fn test_format_relative_date_days_ago() {
    let today = Local::now().date_naive();
    assert_eq!(
        format_relative_date(today - chrono::Duration::days(2)),
        "2 days ago"
    );
    assert_eq!(
        format_relative_date(today - chrono::Duration::days(5)),
        "5 days ago"
    );
}

#[test]
fn test_format_relative_date_in_days() {
    let today = Local::now().date_naive();
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(2)),
        "In 2 days"
    );
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(5)),
        "In 5 days"
    );
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(7)),
        "In 7 days"
    );
}

#[test]
fn test_format_relative_date_next_week() {
    let today = Local::now().date_naive();
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(8)),
        "Next week"
    );
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(10)),
        "Next week"
    );
    assert_eq!(
        format_relative_date(today + chrono::Duration::days(14)),
        "Next week"
    );
}

#[test]
fn test_format_relative_date_far_future() {
    let today = Local::now().date_naive();
    let far_date = today + chrono::Duration::days(30);

    // Should show actual date format for far future
    let result = format_relative_date(far_date);
    assert!(
        result.contains('-'),
        "Far future should show DD-MM-YYYY format"
    );
}
