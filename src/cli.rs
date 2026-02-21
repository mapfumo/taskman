use crate::models::{parse_smart_date, Priority};
use anyhow::{bail, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "taskman")]
#[command(about = "A TUI task manager with quick CLI access")]
#[command(version)]
pub struct Cli {
    #[arg(short, long, value_name = "PATH", help = "Path to SQLite database")]
    pub db: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Add a new task quickly")]
    Add {
        #[arg(help = "Task title")]
        title: String,

        #[arg(short, long, help = "Task priority (low, medium, high)")]
        priority: Option<String>,

        #[arg(short, long, help = "Due: today/tmrw/+3/mon/DD-MM-YYYY")]
        due: Option<String>,

        #[arg(short, long, help = "Category name (default: General)")]
        category: Option<String>,

        #[arg(short = 'D', long, help = "Task description")]
        description: Option<String>,
    },
    #[command(about = "List all tasks (text output)")]
    List {
        #[arg(short, long, help = "Show only focus tasks (due within 24h)")]
        focus: bool,
    },
}

pub fn parse_date(date_str: &str) -> Result<chrono::NaiveDate> {
    match parse_smart_date(date_str) {
        Some(date) => Ok(date),
        None => bail!("Invalid date. Try: today, tomorrow, +3, mon, fri, 25-12-2026"),
    }
}

pub fn parse_priority(priority_str: &str) -> Result<Priority> {
    match Priority::from_str(priority_str) {
        Some(p) => Ok(p),
        None => bail!("Invalid priority. Use: low, medium, or high"),
    }
}
