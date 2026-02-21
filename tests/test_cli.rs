//! CLI integration tests
//! These tests run sequentially to avoid SQLite concurrency issues

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

// Use a mutex to ensure tests run sequentially
static TEST_MUTEX: Mutex<()> = Mutex::new(());

fn get_binary_path() -> PathBuf {
    // Use CARGO_BIN_EXE_taskman if available (cargo test sets this)
    if let Ok(path) = std::env::var("CARGO_BIN_EXE_taskman") {
        return PathBuf::from(path);
    }

    // Fallback to debug build path
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("target");
    path.push("debug");
    path.push("taskman");
    path
}

fn get_test_db_path(test_name: &str) -> PathBuf {
    let temp_dir = std::env::temp_dir();
    temp_dir.join(format!(
        "taskman_cli_{}_{}.db",
        test_name,
        std::process::id()
    ))
}

fn cleanup_db(path: &PathBuf) {
    let _ = std::fs::remove_file(path);
}

// ============================================================================
// Basic CLI Tests
// ============================================================================

#[test]
fn test_cli_version() {
    let _lock = TEST_MUTEX.lock().unwrap();

    let output = Command::new(get_binary_path())
        .args(["--version"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("taskman"));
}

#[test]
fn test_cli_help() {
    let _lock = TEST_MUTEX.lock().unwrap();

    let output = Command::new(get_binary_path())
        .args(["--help"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("taskman"));
    assert!(stdout.contains("add"));
    assert!(stdout.contains("list"));
}

// ============================================================================
// Add Command Tests
// ============================================================================

#[test]
fn test_cli_add_simple_task() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("add_simple");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "add", "CLI Test Task"])
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(output.status.success(), "Command failed: {}", stderr);
    assert!(
        stdout.contains("Added task"),
        "Expected 'Added task' in output: {}",
        stdout
    );
    assert!(
        stdout.contains("CLI Test Task"),
        "Expected task name in output: {}",
        stdout
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_add_with_priority_high() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("add_priority");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "High Priority Task",
            "-p",
            "high",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify via list
    let list_output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "list"])
        .output()
        .expect("Failed to list tasks");

    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(
        stdout.contains("High"),
        "Expected 'High' in list output: {}",
        stdout
    );
    assert!(
        stdout.contains("High Priority Task"),
        "Expected task name: {}",
        stdout
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_add_with_priority_low() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("add_low");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Low Priority Task",
            "-p",
            "low",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());

    cleanup_db(&db_path);
}

// ============================================================================
// Smart Date Tests
// ============================================================================

#[test]
fn test_cli_add_with_smart_date_today() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("smart_today");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Today Task",
            "-d",
            "today",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Failed to add task with 'today': {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify via list - should show "Today"
    let list_output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "list"])
        .output()
        .expect("Failed to list tasks");

    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(
        stdout.contains("Today Task"),
        "Expected task in list: {}",
        stdout
    );
    assert!(
        stdout.contains("Today") || stdout.contains("today"),
        "Expected relative date in list: {}",
        stdout
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_add_with_smart_date_tomorrow() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("smart_tomorrow");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Tomorrow Task",
            "-d",
            "tomorrow",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_add_with_smart_date_plus_days() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("smart_plus");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Plus Task",
            "-d",
            "+3",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_add_with_standard_date() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("std_date");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Future Task",
            "-d",
            "25-12-2026",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify the date appears in list
    let list_output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "list"])
        .output()
        .expect("Failed to list tasks");

    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(stdout.contains("Future Task"));

    cleanup_db(&db_path);
}

// ============================================================================
// List Command Tests
// ============================================================================

#[test]
fn test_cli_list_multiple_tasks() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("list_multi");
    cleanup_db(&db_path);

    // Add some tasks
    Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "add", "List Task 1"])
        .output()
        .unwrap();

    Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "add", "List Task 2"])
        .output()
        .unwrap();

    // List them
    let output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "list"])
        .output()
        .expect("Failed to list tasks");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("List Task 1"),
        "Should contain task 1: {}",
        stdout
    );
    assert!(
        stdout.contains("List Task 2"),
        "Should contain task 2: {}",
        stdout
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_list_shows_status() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("list_status");
    cleanup_db(&db_path);

    Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "add", "Status Task"])
        .output()
        .unwrap();

    let output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "list"])
        .output()
        .expect("Failed to list tasks");

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should show status marker [ ]
    assert!(
        stdout.contains("[ ]"),
        "Should show undone status: {}",
        stdout
    );

    cleanup_db(&db_path);
}

// ============================================================================
// Error Handling Tests
// ============================================================================

#[test]
fn test_cli_invalid_priority() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("invalid_prio");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Test",
            "-p",
            "invalid",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(
        !output.status.success(),
        "Should fail with invalid priority"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Invalid") || stderr.contains("priority") || stderr.contains("error"),
        "Should show error message: {}",
        stderr
    );

    cleanup_db(&db_path);
}

#[test]
fn test_cli_invalid_date() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("invalid_date");
    cleanup_db(&db_path);

    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Test",
            "-d",
            "not-a-date",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success(), "Should fail with invalid date");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Invalid") || stderr.contains("date"),
        "Should show date error: {}",
        stderr
    );

    cleanup_db(&db_path);
}

// ============================================================================
// Full Workflow Test
// ============================================================================

#[test]
fn test_cli_full_workflow() {
    let _lock = TEST_MUTEX.lock().unwrap();
    let db_path = get_test_db_path("workflow");
    cleanup_db(&db_path);

    // 1. Add task with all options
    let output = Command::new(get_binary_path())
        .args([
            "--db",
            db_path.to_str().unwrap(),
            "add",
            "Complete Task",
            "-p",
            "high",
            "-d",
            "tomorrow",
            "-c",
            "Work",
            "-D",
            "Important description",
        ])
        .output()
        .expect("Failed to add task");

    assert!(
        output.status.success(),
        "Add failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // 2. List and verify
    let list_output = Command::new(get_binary_path())
        .args(["--db", db_path.to_str().unwrap(), "list"])
        .output()
        .expect("Failed to list");

    let stdout = String::from_utf8_lossy(&list_output.stdout);
    assert!(stdout.contains("Complete Task"));
    assert!(stdout.contains("High"));

    cleanup_db(&db_path);
}
