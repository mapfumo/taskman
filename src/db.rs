use crate::models::{Category, Priority, Task, TaskStatus, DATE_FORMAT};
use anyhow::Result;
use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Database { conn };
        db.init()?;
        Ok(db)
    }

    fn init(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                position INTEGER NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                description TEXT,
                category_id INTEGER NOT NULL,
                priority TEXT NOT NULL,
                due_date TEXT,
                status TEXT NOT NULL,
                blocked_by_task_id INTEGER,
                created_at TEXT NOT NULL,
                completed_at TEXT,
                FOREIGN KEY (category_id) REFERENCES categories(id),
                FOREIGN KEY (blocked_by_task_id) REFERENCES tasks(id)
            )",
            [],
        )?;

        Category::create_defaults(&self.conn)?;
        Ok(())
    }

    pub fn get_categories(&self) -> Result<Vec<Category>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, position FROM categories ORDER BY position")?;
        let categories = stmt
            .query_map([], |row| {
                Ok(Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    position: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(categories)
    }

    pub fn get_tasks_by_category(&self, category_id: i64) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, description, category_id, priority, due_date, 
                    status, blocked_by_task_id, created_at, completed_at 
             FROM tasks 
             WHERE category_id = ?1
             ORDER BY 
                CASE priority 
                    WHEN 'High' THEN 1 
                    WHEN 'Medium' THEN 2 
                    WHEN 'Low' THEN 3 
                END,
                due_date ASC NULLS LAST,
                created_at DESC",
        )?;
        self.query_tasks(&mut stmt, params![category_id])
    }

    pub fn get_all_tasks(&self) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, description, category_id, priority, due_date, 
                    status, blocked_by_task_id, created_at, completed_at 
             FROM tasks 
             ORDER BY 
                CASE priority 
                    WHEN 'High' THEN 1 
                    WHEN 'Medium' THEN 2 
                    WHEN 'Low' THEN 3 
                END,
                due_date ASC NULLS LAST",
        )?;
        self.query_tasks(&mut stmt, [])
    }

    pub fn get_focus_tasks(&self) -> Result<Vec<Task>> {
        let now = Local::now();
        let tomorrow = now + chrono::Duration::hours(24);
        let tomorrow_str = tomorrow.format(DATE_FORMAT).to_string();

        let mut stmt = self.conn.prepare(
            "SELECT id, title, description, category_id, priority, due_date, 
                    status, blocked_by_task_id, created_at, completed_at 
             FROM tasks 
             WHERE status != 'done' 
               AND (due_date <= ?1 OR due_date IS NULL AND priority = 'High')
             ORDER BY 
                CASE priority 
                    WHEN 'High' THEN 1 
                    WHEN 'Medium' THEN 2 
                    WHEN 'Low' THEN 3 
                END,
                due_date ASC",
        )?;
        self.query_tasks(&mut stmt, params![tomorrow_str])
    }

    fn query_tasks(
        &self,
        stmt: &mut rusqlite::Statement,
        params: impl rusqlite::Params,
    ) -> Result<Vec<Task>> {
        let tasks = stmt
            .query_map(params, |row| {
                let priority_str: String = row.get(4)?;
                let status_str: String = row.get(6)?;
                let due_date_str: Option<String> = row.get(5)?;
                let created_at_str: String = row.get(8)?;
                let completed_at_str: Option<String> = row.get(9)?;

                Ok(Task {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    category_id: row.get(3)?,
                    priority: Priority::from_str(&priority_str).unwrap_or(Priority::Medium),
                    due_date: due_date_str
                        .and_then(|s| chrono::NaiveDate::parse_from_str(&s, DATE_FORMAT).ok()),
                    status: TaskStatus::from_str(&status_str).unwrap_or(TaskStatus::Todo),
                    blocked_by_task_id: row.get(7)?,
                    created_at: chrono::DateTime::parse_from_rfc3339(&created_at_str)
                        .map(|dt| dt.with_timezone(&Local))
                        .unwrap_or_else(|_| Local::now()),
                    completed_at: completed_at_str.and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s)
                            .map(|dt| dt.with_timezone(&Local))
                            .ok()
                    }),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(tasks)
    }

    pub fn add_task(
        &self,
        title: &str,
        description: Option<&str>,
        category_id: i64,
        priority: Priority,
        due_date: Option<chrono::NaiveDate>,
    ) -> Result<i64> {
        let due_str = due_date.map(|d| d.format(DATE_FORMAT).to_string());
        let now = Local::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO tasks (title, description, category_id, priority, due_date, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'todo', ?6)",
            params![title, description, category_id, priority.as_str(), due_str, now],
        )?;

        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_task(&self, task: &Task) -> Result<()> {
        let due_str = task.due_date.map(|d| d.format(DATE_FORMAT).to_string());
        let completed_str = task.completed_at.as_ref().map(|dt| dt.to_rfc3339());

        self.conn.execute(
            "UPDATE tasks SET 
                title = ?1, 
                description = ?2, 
                category_id = ?3, 
                priority = ?4, 
                due_date = ?5, 
                status = ?6,
                blocked_by_task_id = ?7,
                completed_at = ?8
             WHERE id = ?9",
            params![
                task.title,
                task.description,
                task.category_id,
                task.priority.as_str(),
                due_str,
                task.status.as_str(),
                task.blocked_by_task_id,
                completed_str,
                task.id,
            ],
        )?;
        Ok(())
    }

    pub fn delete_task(&self, task_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM tasks WHERE id = ?1", params![task_id])?;
        Ok(())
    }

    pub fn toggle_task_status(&self, task_id: i64) -> Result<()> {
        let task = self.get_task(task_id)?;
        if let Some(mut task) = task {
            task.status = match task.status {
                TaskStatus::Todo | TaskStatus::Blocked => {
                    task.completed_at = Some(Local::now());
                    TaskStatus::Done
                }
                TaskStatus::Done => {
                    task.completed_at = None;
                    TaskStatus::Todo
                }
            };
            self.update_task(&task)?;
        }
        Ok(())
    }

    pub fn get_task(&self, task_id: i64) -> Result<Option<Task>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, description, category_id, priority, due_date, 
                    status, blocked_by_task_id, created_at, completed_at 
             FROM tasks 
             WHERE id = ?1",
        )?;

        let task = stmt
            .query_row(params![task_id], |row| {
                let priority_str: String = row.get(4)?;
                let status_str: String = row.get(6)?;
                let due_date_str: Option<String> = row.get(5)?;
                let created_at_str: String = row.get(8)?;
                let completed_at_str: Option<String> = row.get(9)?;

                Ok(Task {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    category_id: row.get(3)?,
                    priority: Priority::from_str(&priority_str).unwrap_or(Priority::Medium),
                    due_date: due_date_str
                        .and_then(|s| chrono::NaiveDate::parse_from_str(&s, DATE_FORMAT).ok()),
                    status: TaskStatus::from_str(&status_str).unwrap_or(TaskStatus::Todo),
                    blocked_by_task_id: row.get(7)?,
                    created_at: chrono::DateTime::parse_from_rfc3339(&created_at_str)
                        .map(|dt| dt.with_timezone(&Local))
                        .unwrap_or_else(|_| Local::now()),
                    completed_at: completed_at_str.and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s)
                            .map(|dt| dt.with_timezone(&Local))
                            .ok()
                    }),
                })
            })
            .optional()?;

        Ok(task)
    }

    #[allow(dead_code)]
    pub fn get_tasks_blocking(&self, task_id: i64) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, description, category_id, priority, due_date, 
                    status, blocked_by_task_id, created_at, completed_at 
             FROM tasks 
             WHERE blocked_by_task_id = ?1",
        )?;
        self.query_tasks(&mut stmt, params![task_id])
    }
}
