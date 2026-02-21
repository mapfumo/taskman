use crate::db::Database;
use crate::models::{Category, Priority, Task};
use anyhow::Result;

pub enum InputMode {
    Normal,
    Adding,
    Editing,
    ConfirmingDelete,
}

pub enum ViewMode {
    CategoryView,
    FocusView,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaneFocus {
    Categories,
    Tasks,
    Details,
}

pub struct App {
    pub categories: Vec<Category>,
    pub tasks: Vec<Task>,
    pub selected_category_idx: usize,
    pub selected_task_idx: usize,
    pub input_mode: InputMode,
    pub view_mode: ViewMode,
    pub pane_focus: PaneFocus,
    pub input_buffer: String,
    pub input_field: InputField,
    pub edit_task: Option<Task>,
    pub status_message: String,
    pub marked_tasks: std::collections::HashSet<i64>, // Tasks marked for batch delete
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum InputField {
    Title,
    Description,
    Priority,
    DueDate,
    Category,
}

impl InputField {
    pub fn next(&self) -> InputField {
        match self {
            InputField::Title => InputField::Description,
            InputField::Description => InputField::Priority,
            InputField::Priority => InputField::DueDate,
            InputField::DueDate => InputField::Category,
            InputField::Category => InputField::Title,
        }
    }

    pub fn prev(&self) -> InputField {
        match self {
            InputField::Title => InputField::Category,
            InputField::Description => InputField::Title,
            InputField::Priority => InputField::Description,
            InputField::DueDate => InputField::Priority,
            InputField::Category => InputField::DueDate,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            InputField::Title => "Title",
            InputField::Description => "Description",
            InputField::Priority => "Priority (h/m/l or high/medium/low)",
            InputField::DueDate => "Due: today/tmrw/+3/mon/DD-MM-YYYY",
            InputField::Category => "Category (name or index)",
        }
    }
}

impl App {
    pub fn new(db: &Database) -> Result<Self> {
        let categories = db.get_categories()?;
        let tasks = if !categories.is_empty() {
            db.get_tasks_by_category(categories[0].id)?
        } else {
            vec![]
        };

        Ok(App {
            categories,
            tasks,
            selected_category_idx: 0,
            selected_task_idx: 0,
            input_mode: InputMode::Normal,
            view_mode: ViewMode::CategoryView,
            pane_focus: PaneFocus::Tasks,
            input_buffer: String::new(),
            input_field: InputField::Title,
            edit_task: None,
            status_message: String::new(),
            marked_tasks: std::collections::HashSet::new(),
        })
    }

    pub fn refresh_tasks(&mut self, db: &Database) -> Result<()> {
        self.tasks = match self.view_mode {
            ViewMode::CategoryView => {
                if let Some(cat) = self.categories.get(self.selected_category_idx) {
                    db.get_tasks_by_category(cat.id)?
                } else {
                    vec![]
                }
            }
            ViewMode::FocusView => db.get_focus_tasks()?,
        };

        // Ensure selected index is valid
        if self.selected_task_idx >= self.tasks.len() && !self.tasks.is_empty() {
            self.selected_task_idx = self.tasks.len() - 1;
        } else if self.tasks.is_empty() {
            self.selected_task_idx = 0;
        }
        Ok(())
    }

    pub fn next_task(&mut self) {
        if !self.tasks.is_empty() && self.selected_task_idx < self.tasks.len() - 1 {
            self.selected_task_idx += 1;
        }
    }

    pub fn prev_task(&mut self) {
        if self.selected_task_idx > 0 {
            self.selected_task_idx -= 1;
        }
    }

    pub fn next_category(&mut self) {
        if !self.categories.is_empty() && self.selected_category_idx < self.categories.len() - 1 {
            self.selected_category_idx += 1;
        }
    }

    pub fn prev_category(&mut self) {
        if self.selected_category_idx > 0 {
            self.selected_category_idx -= 1;
        }
    }

    pub fn focus_left(&mut self) {
        match self.pane_focus {
            PaneFocus::Tasks => self.pane_focus = PaneFocus::Categories,
            PaneFocus::Details => self.pane_focus = PaneFocus::Tasks,
            PaneFocus::Categories => {} // Already at leftmost
        }
    }

    pub fn focus_right(&mut self) {
        match self.view_mode {
            ViewMode::CategoryView => {
                match self.pane_focus {
                    PaneFocus::Categories => self.pane_focus = PaneFocus::Tasks,
                    PaneFocus::Tasks => self.pane_focus = PaneFocus::Details,
                    PaneFocus::Details => {} // Already at rightmost
                }
            }
            ViewMode::FocusView => match self.pane_focus {
                PaneFocus::Tasks => self.pane_focus = PaneFocus::Details,
                PaneFocus::Details => self.pane_focus = PaneFocus::Tasks,
                _ => self.pane_focus = PaneFocus::Tasks,
            },
        }
    }

    pub fn get_selected_task(&self) -> Option<&Task> {
        self.tasks.get(self.selected_task_idx)
    }

    pub fn get_selected_category(&self) -> Option<&Category> {
        self.categories.get(self.selected_category_idx)
    }

    pub fn toggle_focus_mode(&mut self, db: &Database) -> Result<()> {
        self.view_mode = match self.view_mode {
            ViewMode::CategoryView => ViewMode::FocusView,
            ViewMode::FocusView => ViewMode::CategoryView,
        };
        self.selected_task_idx = 0;
        self.refresh_tasks(db)?;
        Ok(())
    }

    pub fn start_adding(&mut self) {
        self.input_mode = InputMode::Adding;
        self.input_field = InputField::Title;
        self.input_buffer.clear();

        // Create a new task with defaults
        let category_id = self.get_selected_category().map(|c| c.id).unwrap_or(1);
        let today = chrono::Local::now().date_naive();
        self.edit_task = Some(crate::models::Task {
            id: 0, // Will be assigned by database
            title: String::new(),
            description: None,
            category_id,
            priority: crate::models::Priority::Medium,
            due_date: Some(today + chrono::Duration::days(3)), // Default: +3 days
            status: crate::models::TaskStatus::Todo,
            blocked_by_task_id: None,
            created_at: chrono::Local::now(),
            completed_at: None,
        });
    }

    pub fn start_editing(&mut self) {
        if let Some(task) = self.tasks.get(self.selected_task_idx) {
            let task = task.clone();
            self.input_buffer = task.title.clone();
            self.edit_task = Some(task);
            self.input_mode = InputMode::Editing;
            self.input_field = InputField::Title;
        }
    }

    pub fn cancel_input(&mut self) {
        self.input_mode = InputMode::Normal;
        self.input_buffer.clear();
        self.edit_task = None;
    }

    pub fn next_input_field(&mut self) {
        self.save_current_field();
        self.input_field = self.input_field.next();
        self.load_current_field();
    }

    pub fn prev_input_field(&mut self) {
        self.save_current_field();
        self.input_field = self.input_field.prev();
        self.load_current_field();
    }

    fn save_current_field(&mut self) {
        if let Some(ref mut task) = self.edit_task {
            match self.input_field {
                InputField::Title => task.title = self.input_buffer.clone(),
                InputField::Description => {
                    task.description = if self.input_buffer.is_empty() {
                        None
                    } else {
                        Some(self.input_buffer.clone())
                    }
                }
                InputField::Priority => {
                    // Accept partial matches (h = high, m = medium, l = low)
                    let input_lower = self.input_buffer.to_lowercase();
                    let priority = if input_lower.starts_with('h') {
                        Some(Priority::High)
                    } else if input_lower.starts_with('l') {
                        Some(Priority::Low)
                    } else if input_lower.starts_with('m') {
                        Some(Priority::Medium)
                    } else {
                        Priority::from_str(&self.input_buffer)
                    };
                    if let Some(p) = priority {
                        task.priority = p;
                    }
                }
                InputField::DueDate => {
                    task.due_date = if self.input_buffer.is_empty() {
                        None
                    } else {
                        crate::models::parse_smart_date(&self.input_buffer)
                    }
                }
                InputField::Category => {
                    // Try to parse as index first, then try name match
                    if let Ok(idx) = self.input_buffer.parse::<usize>() {
                        if idx < self.categories.len() {
                            task.category_id = self.categories[idx].id;
                        }
                    } else {
                        // Try matching by name (case-insensitive prefix match)
                        let input_lower = self.input_buffer.to_lowercase();
                        if let Some(cat) = self
                            .categories
                            .iter()
                            .find(|c| c.name.to_lowercase().starts_with(&input_lower))
                        {
                            task.category_id = cat.id;
                        }
                    }
                }
            }
        }
    }

    fn load_current_field(&mut self) {
        if let Some(ref task) = self.edit_task {
            self.input_buffer = match self.input_field {
                InputField::Title => task.title.clone(),
                InputField::Description => task.description.clone().unwrap_or_default(),
                InputField::Priority => task.priority.as_str().to_string(),
                // For DueDate, show the absolute date format so it can be re-parsed
                InputField::DueDate => task.format_due_date_absolute(),
                InputField::Category => self
                    .categories
                    .iter()
                    .find(|c| c.id == task.category_id)
                    .map(|c| c.name.clone())
                    .unwrap_or_default(),
            };
        } else {
            self.input_buffer.clear();
        }
    }

    pub fn delete_selected_task(&mut self, db: &Database) -> Result<()> {
        if let Some(task) = self.get_selected_task() {
            let task_id = task.id;
            db.delete_task(task_id)?;
            self.status_message = "Task deleted".to_string();
            self.refresh_tasks(db)?;
        }
        Ok(())
    }

    pub fn toggle_mark_task(&mut self) {
        if let Some(task) = self.get_selected_task() {
            let task_id = task.id;
            if self.marked_tasks.contains(&task_id) {
                self.marked_tasks.remove(&task_id);
                self.status_message = format!("Task {} unmarked", task_id);
            } else {
                self.marked_tasks.insert(task_id);
                self.status_message = format!("Task {} marked for deletion", task_id);
            }
        }
    }

    pub fn delete_marked_tasks(&mut self, db: &Database) -> Result<()> {
        if self.marked_tasks.is_empty() {
            self.status_message = "No tasks marked for deletion".to_string();
            return Ok(());
        }

        let count = self.marked_tasks.len();
        for task_id in &self.marked_tasks {
            db.delete_task(*task_id)?;
        }
        self.marked_tasks.clear();
        self.status_message = format!("{} tasks deleted", count);
        self.refresh_tasks(db)?;
        Ok(())
    }

    pub fn is_task_marked(&self, task_id: i64) -> bool {
        self.marked_tasks.contains(&task_id)
    }

    pub fn clear_marks(&mut self) {
        self.marked_tasks.clear();
        self.status_message = "Marks cleared".to_string();
    }

    pub fn toggle_task_status(&mut self, db: &Database) -> Result<()> {
        if let Some(task) = self.get_selected_task() {
            let task_id = task.id;
            db.toggle_task_status(task_id)?;
            self.refresh_tasks(db)?;
        }
        Ok(())
    }
}
