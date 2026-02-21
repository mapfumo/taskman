use chrono::{Datelike, Local, NaiveDate};
use taskman::models::*;

#[test]
fn test_parse_smart_date_today() {
    let today = Local::now().date_naive();

    assert_eq!(parse_smart_date("today"), Some(today));
    assert_eq!(parse_smart_date("t"), Some(today));
    assert_eq!(parse_smart_date("TODAY"), Some(today));
    assert_eq!(parse_smart_date("Today"), Some(today));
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
    assert_eq!(parse_smart_date("YESTERDAY"), Some(yesterday));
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
    // We can't predict the exact date without knowing today's weekday,
    // but we can verify it returns a future date
    let today = Local::now().date_naive();

    let weekdays = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let long_weekdays = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ];

    for day in &weekdays {
        let result = parse_smart_date(day);
        assert!(result.is_some(), "Should parse '{}'", day);
        let date = result.unwrap();
        assert!(date >= today, "'{}' should be today or future", day);
        assert!(
            date <= today + chrono::Duration::days(7),
            "'{}' should be within 7 days",
            day
        );
    }

    for day in &long_weekdays {
        let result = parse_smart_date(day);
        assert!(result.is_some(), "Should parse '{}'", day);
    }
}

#[test]
fn test_parse_smart_date_end_of_month() {
    let today = Local::now().date_naive();
    let result = parse_smart_date("eom").expect("Should parse eom");

    // End of month should be the last day of current month
    assert!(result >= today, "EOM should be today or later");

    // Next day should be 1st of next month
    let next_day = result + chrono::Duration::days(1);
    assert_eq!(next_day.day(), 1, "Day after EOM should be 1st");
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
}

#[test]
fn test_parse_smart_date_invalid() {
    assert_eq!(parse_smart_date("invalid"), None);
    assert_eq!(parse_smart_date(""), None);
    assert_eq!(parse_smart_date("32-12-2026"), None); // Invalid day
    assert_eq!(parse_smart_date("12-25-2026"), None); // Wrong format (MM-DD-YYYY)
    assert_eq!(parse_smart_date("not-a-date"), None);
    assert_eq!(parse_smart_date("++5"), None);
}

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
        format_relative_date(today + chrono::Duration::days(14)),
        "Next week"
    );
}

#[test]
fn test_format_relative_date_far_future() {
    let today = Local::now().date_naive();
    let far_date = today + chrono::Duration::days(30);
    assert_eq!(
        format_relative_date(far_date),
        far_date.format(DATE_FORMAT).to_string()
    );
}
