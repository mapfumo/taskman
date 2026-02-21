use crate::db::Database;
use crate::models::parse_smart_date;
use crate::tui::app::{App, InputField, InputMode, PaneFocus};
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_key_event(key: KeyEvent, app: &mut App, db: &Database) -> Result<bool> {
    match app.input_mode {
        InputMode::Normal => handle_normal_mode(key, app, db),
        InputMode::Adding | InputMode::Editing => handle_input_mode(key, app, db),
        InputMode::ConfirmingDelete => handle_confirm_mode(key, app, db),
    }
}

fn handle_normal_mode(key: KeyEvent, app: &mut App, db: &Database) -> Result<bool> {
    use KeyCode::*;

    match key.code {
        // Quit - only 'q', not Esc
        Char('q') => return Ok(true),

        // Navigation within current pane
        Up | Char('k') => {
            match app.pane_focus {
                PaneFocus::Categories => {
                    app.prev_category();
                    app.clear_marks();
                    // Always refresh from DB when switching categories
                    app.refresh_tasks(db)?;
                }
                PaneFocus::Tasks => app.prev_task(),
                PaneFocus::Details => {} // Details scroll handled separately if needed
            }
        }
        Down | Char('j') => {
            match app.pane_focus {
                PaneFocus::Categories => {
                    app.next_category();
                    app.clear_marks();
                    // Always refresh from DB when switching categories
                    app.refresh_tasks(db)?;
                }
                PaneFocus::Tasks => app.next_task(),
                PaneFocus::Details => {}
            }
        }

        // Pane navigation - left/right arrows move between panes
        Left | Char('h') => {
            app.focus_left();
            // Always refresh from DB on pane transition
            app.refresh_tasks(db)?;
        }
        Right | Char('l') => {
            app.focus_right();
            // Always refresh from DB on pane transition
            app.refresh_tasks(db)?;
        }

        // Category switching shortcuts: [ and ] or < and >
        Char('<') | Char('[') => {
            app.prev_category();
            app.refresh_tasks(db)?;
        }
        Char('>') | Char(']') => {
            app.next_category();
            app.refresh_tasks(db)?;
        }

        // Actions (only work when Tasks pane is focused)
        Char('a') => app.start_adding(),
        Char('e') | Enter => {
            if app.pane_focus == PaneFocus::Tasks {
                app.start_editing();
            }
        }
        Char('d') => {
            if app.pane_focus == PaneFocus::Tasks {
                app.input_mode = InputMode::ConfirmingDelete;
            }
        }
        Char('D') => {
            if app.pane_focus == PaneFocus::Tasks {
                app.delete_marked_tasks(db)?;
            }
        }
        Char('m') => {
            if app.pane_focus == PaneFocus::Tasks {
                app.toggle_mark_task();
            }
        }
        Char('c') => {
            app.clear_marks();
        }
        Char(' ') => {
            if app.pane_focus == PaneFocus::Tasks {
                app.toggle_task_status(db)?;
            }
        }
        Char('f') => app.toggle_focus_mode(db)?,

        // Page navigation
        PageUp => {
            for _ in 0..10 {
                app.prev_task();
            }
        }
        PageDown => {
            for _ in 0..10 {
                app.next_task();
            }
        }
        Home => app.selected_task_idx = 0,
        End => {
            if !app.tasks.is_empty() {
                app.selected_task_idx = app.tasks.len() - 1;
            }
        }

        _ => {}
    }

    Ok(false)
}

fn handle_input_mode(key: KeyEvent, app: &mut App, db: &Database) -> Result<bool> {
    use KeyCode::*;

    match key.code {
        Esc => {
            // ESC now saves and exits (not cancel)
            return submit_new_task(app, db);
        }
        Enter => {
            // Check if we're on the last field or should submit
            if app.input_field == InputField::Category {
                // Build the task from form data and save
                return submit_new_task(app, db);
            } else {
                app.next_input_field();
            }
        }
        Tab => {
            if key.modifiers.contains(KeyModifiers::SHIFT) {
                app.prev_input_field();
            } else {
                app.next_input_field();
            }
        }
        Up => app.prev_input_field(),
        Down => app.next_input_field(),
        Backspace => {
            app.input_buffer.pop();
        }
        Char(c) => {
            app.input_buffer.push(c);
        }
        _ => {}
    }

    Ok(false)
}

fn handle_confirm_mode(key: KeyEvent, app: &mut App, db: &Database) -> Result<bool> {
    use KeyCode::*;

    match key.code {
        Char('y') | Char('Y') => {
            app.delete_selected_task(db)?;
            app.input_mode = InputMode::Normal;
        }
        Char('n') | Char('N') | Esc => {
            app.input_mode = InputMode::Normal;
        }
        _ => {}
    }

    Ok(false)
}

fn submit_new_task(app: &mut App, db: &Database) -> Result<bool> {
    use crate::models::Priority;
    use crate::tui::app::InputMode;

    // First, save the current input buffer to the current field
    if let Some(ref mut task) = app.edit_task {
        match app.input_field {
            InputField::Title => task.title = app.input_buffer.clone(),
            InputField::Description => {
                task.description = if app.input_buffer.is_empty() {
                    None
                } else {
                    Some(app.input_buffer.clone())
                }
            }
            InputField::Priority => {
                if let Some(p) = Priority::from_str(&app.input_buffer) {
                    task.priority = p;
                }
            }
            InputField::DueDate => {
                task.due_date = if app.input_buffer.is_empty() {
                    None
                } else {
                    parse_smart_date(&app.input_buffer)
                }
            }
            InputField::Category => {
                if let Ok(idx) = app.input_buffer.parse::<usize>() {
                    if idx < app.categories.len() {
                        task.category_id = app.categories[idx].id;
                    }
                }
            }
        }
    }

    // Now read the values from edit_task
    let (title, description, priority, due_date, category_id) =
        if let Some(ref task) = app.edit_task {
            (
                task.title.clone(),
                task.description.clone(),
                Some(task.priority),
                task.due_date,
                task.category_id,
            )
        } else {
            app.cancel_input();
            return Ok(false);
        };

    if title.trim().is_empty() {
        app.status_message = "Title cannot be empty".to_string();
        return Ok(false);
    }

    match app.input_mode {
        InputMode::Adding => {
            db.add_task(
                &title,
                description.as_deref(),
                category_id,
                priority.unwrap_or(Priority::Medium),
                due_date,
            )?;
            app.status_message = "Task added".to_string();
        }
        InputMode::Editing => {
            // Update the task in the database
            if let Some(ref task) = app.edit_task {
                db.update_task(task)?;
                app.status_message = "Task updated".to_string();
            }
        }
        _ => {}
    }

    app.cancel_input();
    app.refresh_tasks(db)?;
    Ok(false)
}
