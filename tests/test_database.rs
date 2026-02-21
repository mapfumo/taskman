//! Tests for database operations
//! Uses in-memory SQLite for safe concurrent testing

use std::path::PathBuf;
use taskman::db::Database;
use taskman::models::*;

/// Create a new in-memory database for testing
fn create_test_db() -> Database {
    // Use file-based temp db with unique name to avoid SQLite locking issues
    let temp_dir = std::env::temp_dir();
    let unique_id = format!(
        "memdb_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let db_path = temp_dir.join(format!("{}.db", unique_id));

    Database::new(&db_path).expect("Failed to create test database")
}

/// Create a test database at a specific path (for tests that need persistence)
fn create_test_db_at(path: &PathBuf) -> Database {
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    // Remove if exists
    let _ = std::fs::remove_file(path);

    Database::new(path).expect("Failed to create test database")
}

// ============================================================================
// Database Initialization Tests
// ============================================================================

#[test]
fn test_database_initialization() {
    let db = create_test_db();

    // Should have default categories
    let categories = db.get_categories().expect("Failed to get categories");
    assert_eq!(categories.len(), 3, "Should have 3 default categories");
    assert_eq!(categories[0].name, "General");
    assert_eq!(categories[1].name, "Work");
    assert_eq!(categories[2].name, "Urgent");
}

#[test]
fn test_default_categories_have_ids() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    for cat in &categories {
        assert!(cat.id > 0, "Category should have positive ID");
    }
}

// ============================================================================
// Task CRUD Tests
// ============================================================================

#[test]
fn test_add_and_get_task() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");
    let general_id = categories[0].id;

    // Add a task
    let task_id = db
        .add_task(
            "Test task",
            Some("Test description"),
            general_id,
            Priority::High,
            None,
        )
        .expect("Failed to add task");

    assert!(task_id > 0, "Task ID should be positive");

    // Retrieve the task
    let task = db
        .get_task(task_id)
        .expect("Failed to get task")
        .expect("Task not found");

    assert_eq!(task.title, "Test task");
    assert_eq!(task.description, Some("Test description".to_string()));
    assert_eq!(task.category_id, general_id);
    assert_eq!(task.priority, Priority::High);
    assert_eq!(task.status, TaskStatus::Todo);
    assert!(task.due_date.is_none());
}

#[test]
fn test_add_task_without_description() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let task_id = db
        .add_task(
            "Task without description",
            None,
            categories[0].id,
            Priority::Medium,
            None,
        )
        .expect("Failed to add task");

    let task = db.get_task(task_id).unwrap().unwrap();
    assert_eq!(task.title, "Task without description");
    assert_eq!(task.description, None);
}

#[test]
fn test_add_task_with_due_date() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let due_date = chrono::NaiveDate::from_ymd_opt(2026, 12, 25);

    let task_id = db
        .add_task(
            "Task with date",
            None,
            categories[0].id,
            Priority::Medium,
            due_date,
        )
        .expect("Failed to add task");

    let task = db.get_task(task_id).unwrap().unwrap();
    assert_eq!(task.due_date, due_date);
}

#[test]
fn test_get_nonexistent_task() {
    let db = create_test_db();

    let result = db
        .get_task(99999)
        .expect("Should not error on missing task");
    assert!(result.is_none(), "Should return None for nonexistent task");
}

#[test]
fn test_update_task() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let task_id = db
        .add_task(
            "Original title",
            None,
            categories[0].id,
            Priority::Low,
            None,
        )
        .unwrap();

    // Get and modify task
    let mut task = db.get_task(task_id).unwrap().unwrap();
    task.title = "Updated title".to_string();
    task.priority = Priority::High;
    task.description = Some("Added description".to_string());

    // Update
    db.update_task(&task).expect("Failed to update task");

    // Verify
    let updated = db.get_task(task_id).unwrap().unwrap();
    assert_eq!(updated.title, "Updated title");
    assert_eq!(updated.priority, Priority::High);
    assert_eq!(updated.description, Some("Added description".to_string()));

    // Original fields should be preserved
    assert_eq!(updated.id, task_id);
    assert_eq!(updated.category_id, categories[0].id);
}

#[test]
fn test_delete_task() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let task_id = db
        .add_task(
            "To be deleted",
            None,
            categories[0].id,
            Priority::Medium,
            None,
        )
        .unwrap();

    // Verify it exists
    assert!(db.get_task(task_id).unwrap().is_some());

    // Delete
    db.delete_task(task_id).expect("Failed to delete task");

    // Verify it's gone
    assert!(db.get_task(task_id).unwrap().is_none());
}

// ============================================================================
// Task Listing Tests
// ============================================================================

#[test]
fn test_get_tasks_by_category() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let general_id = categories[0].id;
    let work_id = categories[1].id;

    // Add tasks to different categories
    db.add_task("General task 1", None, general_id, Priority::Medium, None)
        .unwrap();
    db.add_task("General task 2", None, general_id, Priority::Low, None)
        .unwrap();
    db.add_task("Work task 1", None, work_id, Priority::High, None)
        .unwrap();

    // Get tasks by category
    let general_tasks = db
        .get_tasks_by_category(general_id)
        .expect("Failed to get tasks");
    assert_eq!(general_tasks.len(), 2, "Should have 2 general tasks");

    let work_tasks = db
        .get_tasks_by_category(work_id)
        .expect("Failed to get tasks");
    assert_eq!(work_tasks.len(), 1, "Should have 1 work task");
    assert_eq!(work_tasks[0].title, "Work task 1");
}

#[test]
fn test_get_all_tasks() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    // Add tasks to different categories
    db.add_task("Task 1", None, categories[0].id, Priority::Medium, None)
        .unwrap();
    db.add_task("Task 2", None, categories[1].id, Priority::High, None)
        .unwrap();
    db.add_task("Task 3", None, categories[2].id, Priority::Low, None)
        .unwrap();

    let all_tasks = db.get_all_tasks().expect("Failed to get all tasks");
    assert_eq!(all_tasks.len(), 3, "Should have 3 total tasks");
}

#[test]
fn test_empty_category_returns_empty_list() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    // Don't add any tasks, just check that we get an empty list
    let tasks = db.get_tasks_by_category(categories[0].id).unwrap();
    assert!(tasks.is_empty(), "Empty category should return empty list");
}

// ============================================================================
// Task Status Tests
// ============================================================================

#[test]
fn test_toggle_task_status_todo_to_done() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let task_id = db
        .add_task(
            "Toggle test",
            None,
            categories[0].id,
            Priority::Medium,
            None,
        )
        .unwrap();

    // Initial state should be Todo
    let task = db.get_task(task_id).unwrap().unwrap();
    assert_eq!(task.status, TaskStatus::Todo);
    assert!(task.completed_at.is_none());

    // Toggle to Done
    db.toggle_task_status(task_id).expect("Failed to toggle");
    let task = db.get_task(task_id).unwrap().unwrap();
    assert_eq!(task.status, TaskStatus::Done);
    assert!(
        task.completed_at.is_some(),
        "Completed task should have timestamp"
    );
}

#[test]
fn test_toggle_task_status_done_to_todo() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    let task_id = db
        .add_task(
            "Toggle test",
            None,
            categories[0].id,
            Priority::Medium,
            None,
        )
        .unwrap();

    // Toggle to Done first
    db.toggle_task_status(task_id).unwrap();

    // Toggle back to Todo
    db.toggle_task_status(task_id)
        .expect("Failed to toggle back");
    let task = db.get_task(task_id).unwrap().unwrap();
    assert_eq!(task.status, TaskStatus::Todo);
    assert!(
        task.completed_at.is_none(),
        "Reopened task should not have timestamp"
    );
}

#[test]
fn test_toggle_nonexistent_task() {
    let db = create_test_db();

    // Should not panic or error
    let result = db.toggle_task_status(99999);
    assert!(result.is_ok(), "Toggling nonexistent task should not error");
}

// ============================================================================
// Priority Sorting Tests
// ============================================================================

#[test]
fn test_task_priority_sorting() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    // Add tasks with different priorities (in reverse order)
    db.add_task("Low priority", None, categories[0].id, Priority::Low, None)
        .unwrap();
    db.add_task(
        "High priority",
        None,
        categories[0].id,
        Priority::High,
        None,
    )
    .unwrap();
    db.add_task(
        "Medium priority",
        None,
        categories[0].id,
        Priority::Medium,
        None,
    )
    .unwrap();

    // Get tasks - should be sorted by priority (High, Medium, Low)
    let tasks = db.get_tasks_by_category(categories[0].id).unwrap();

    assert_eq!(tasks[0].priority, Priority::High, "First should be High");
    assert_eq!(
        tasks[1].priority,
        Priority::Medium,
        "Second should be Medium"
    );
    assert_eq!(tasks[2].priority, Priority::Low, "Third should be Low");
}

#[test]
fn test_priority_sorting_with_same_priority() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    // Add multiple tasks with same priority
    db.add_task(
        "First medium",
        None,
        categories[0].id,
        Priority::Medium,
        None,
    )
    .unwrap();
    db.add_task(
        "Second medium",
        None,
        categories[0].id,
        Priority::Medium,
        None,
    )
    .unwrap();

    let tasks = db.get_tasks_by_category(categories[0].id).unwrap();
    assert_eq!(tasks.len(), 2);
    // Both should be Medium priority
    assert_eq!(tasks[0].priority, Priority::Medium);
    assert_eq!(tasks[1].priority, Priority::Medium);
}

// ============================================================================
// Focus Mode Tests
// ============================================================================

#[test]
fn test_get_focus_tasks_excludes_done() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");
    let today = chrono::Local::now().date_naive();

    // Add a task due today (todo)
    let task1_id = db
        .add_task(
            "Today todo",
            None,
            categories[0].id,
            Priority::High,
            Some(today),
        )
        .unwrap();

    // Add a task due today but done
    let task2_id = db
        .add_task(
            "Today done",
            None,
            categories[0].id,
            Priority::High,
            Some(today),
        )
        .unwrap();
    db.toggle_task_status(task2_id).unwrap(); // Mark as done

    let focus_tasks = db.get_focus_tasks().expect("Failed to get focus tasks");

    // Should include the todo task
    assert!(
        focus_tasks.iter().any(|t| t.id == task1_id),
        "Should include todo task"
    );
    // Should NOT include the done task
    assert!(
        !focus_tasks.iter().any(|t| t.id == task2_id),
        "Should exclude done task"
    );
}

// ============================================================================
// Task Persistence Tests (using file-based DB)
// ============================================================================

#[test]
fn test_task_persists_across_connections() {
    let temp_dir = std::env::temp_dir();
    let db_path = temp_dir.join(format!("persist_test_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db_path);

    // Create first connection and add task
    {
        let db = create_test_db_at(&db_path);
        let categories = db.get_categories().unwrap();
        db.add_task(
            "Persistent task",
            None,
            categories[0].id,
            Priority::High,
            None,
        )
        .unwrap();
    } // db dropped here

    // Create new connection and verify task exists
    {
        let db = Database::new(&db_path).expect("Failed to reopen database");
        let tasks = db.get_all_tasks().unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Persistent task");
    }

    // Cleanup
    let _ = std::fs::remove_file(&db_path);
}

// ============================================================================
// Multi-Delete Tests
// ============================================================================

#[test]
fn test_delete_multiple_tasks() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    // Add multiple tasks
    let task1_id = db
        .add_task("Task 1", None, categories[0].id, Priority::Medium, None)
        .unwrap();
    let task2_id = db
        .add_task("Task 2", None, categories[0].id, Priority::High, None)
        .unwrap();
    let task3_id = db
        .add_task("Task 3", None, categories[0].id, Priority::Low, None)
        .unwrap();

    // Verify all exist
    let tasks = db.get_all_tasks().unwrap();
    assert_eq!(tasks.len(), 3);

    // Delete task1 and task2
    db.delete_task(task1_id).unwrap();
    db.delete_task(task2_id).unwrap();

    // Verify only task3 remains
    let tasks = db.get_all_tasks().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].id, task3_id);
    assert_eq!(tasks[0].title, "Task 3");

    // Verify deleted tasks don't exist
    assert!(db.get_task(task1_id).unwrap().is_none());
    assert!(db.get_task(task2_id).unwrap().is_none());
}

#[test]
fn test_delete_all_tasks_in_category() {
    let db = create_test_db();
    let categories = db.get_categories().expect("Failed to get categories");

    // Add tasks to one category
    db.add_task("Task 1", None, categories[0].id, Priority::Medium, None)
        .unwrap();
    db.add_task("Task 2", None, categories[0].id, Priority::High, None)
        .unwrap();

    // Add task to different category
    db.add_task("Other task", None, categories[1].id, Priority::Low, None)
        .unwrap();

    // Get tasks in first category
    let tasks = db.get_tasks_by_category(categories[0].id).unwrap();
    assert_eq!(tasks.len(), 2);

    // Delete all tasks in first category
    for task in &tasks {
        db.delete_task(task.id).unwrap();
    }

    // Verify first category is empty
    let tasks = db.get_tasks_by_category(categories[0].id).unwrap();
    assert!(tasks.is_empty());

    // Verify other category still has its task
    let other_tasks = db.get_tasks_by_category(categories[1].id).unwrap();
    assert_eq!(other_tasks.len(), 1);
    assert_eq!(other_tasks[0].title, "Other task");
}
