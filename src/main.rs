mod cli;
mod db;
mod models;
mod tui;

use crate::cli::{parse_date, parse_priority, Cli, Commands};
use crate::db::Database;
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Determine database path
    let db_path = cli
        .db
        .map(PathBuf::from)
        .unwrap_or_else(|| default_db_path());

    // Ensure parent directory exists
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let db = Database::new(&db_path)?;

    match cli.command {
        None => {
            // Launch TUI
            let mut tui = tui::Tui::new()?;
            tui.run(&db)?;
        }
        Some(Commands::Add {
            title,
            priority,
            due,
            category,
            description,
        }) => {
            // Quick add from CLI
            let priority = priority
                .map(|p| parse_priority(&p))
                .transpose()?
                .unwrap_or(models::Priority::Medium);

            let due_date = due.map(|d| parse_date(&d)).transpose()?;

            // Find category
            let categories = db.get_categories()?;
            let category_id = if let Some(cat_name) = category {
                categories
                    .iter()
                    .find(|c| c.name.to_lowercase() == cat_name.to_lowercase())
                    .map(|c| c.id)
                    .unwrap_or_else(|| categories[0].id)
            } else {
                categories[0].id
            };

            let task_id = db.add_task(
                &title,
                description.as_deref(),
                category_id,
                priority,
                due_date,
            )?;
            println!("Added task #{}: {}", task_id, title);
        }
        Some(Commands::List { focus }) => {
            let tasks = if focus {
                db.get_focus_tasks()?
            } else {
                db.get_all_tasks()?
            };

            let categories = db.get_categories()?;
            let cat_map: std::collections::HashMap<i64, String> =
                categories.into_iter().map(|c| (c.id, c.name)).collect();

            for task in tasks {
                let status = match task.status {
                    models::TaskStatus::Done => "[x]",
                    models::TaskStatus::Todo => "[ ]",
                    models::TaskStatus::Blocked => "[!]",
                };
                let cat_name = cat_map.get(&task.category_id).cloned().unwrap_or_default();
                let due = task.format_due_date();
                println!(
                    "{} {} | {} | {} | {} | {}",
                    status,
                    task.id,
                    task.priority.as_str(),
                    cat_name,
                    due,
                    task.title
                );
            }
        }
    }

    Ok(())
}

fn default_db_path() -> PathBuf {
    let home = dirs::home_dir().expect("Could not find home directory");
    home.join(".local/share/taskman/tasks.db")
}
