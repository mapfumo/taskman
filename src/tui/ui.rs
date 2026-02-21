use crate::models::{Priority, Task, TaskStatus, DATE_FORMAT};
use crate::tui::app::{App, InputField, InputMode, PaneFocus, ViewMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, Padding, Paragraph, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(f.size());

    let main_area = chunks[0];
    let bottom_bar = chunks[1];

    // Main content area
    match app.view_mode {
        ViewMode::CategoryView => draw_category_view(f, app, main_area),
        ViewMode::FocusView => draw_focus_view(f, app, main_area),
    }

    // Bottom help bar
    draw_bottom_bar(f, app, bottom_bar);

    // Input dialog if in adding/editing mode
    match app.input_mode {
        InputMode::Adding | InputMode::Editing => draw_input_dialog(f, app),
        InputMode::ConfirmingDelete => draw_confirm_dialog(f, app),
        _ => {}
    }
}

fn draw_category_view(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(50),
            Constraint::Percentage(30),
        ])
        .split(area);

    draw_categories(f, app, chunks[0]);
    draw_task_list(f, app, chunks[1]);
    draw_task_details(f, app, chunks[2]);
}

fn draw_focus_view(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    draw_focus_task_list(f, app, chunks[0]);
    draw_task_details(f, app, chunks[1]);
}

fn draw_categories(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .categories
        .iter()
        .enumerate()
        .map(|(i, cat)| {
            let style = if i == app.selected_category_idx {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(cat.name.clone()).style(style)
        })
        .collect();

    let border_color = if app.pane_focus == PaneFocus::Categories {
        Color::Yellow
    } else {
        Color::Blue
    };

    let categories = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Categories ")
            .border_style(Style::default().fg(border_color)),
    );

    f.render_widget(categories, area);
}

fn draw_task_list(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            task_to_list_item(
                task,
                i == app.selected_task_idx,
                app.is_task_marked(task.id),
            )
        })
        .collect();

    let title = if let Some(cat) = app.get_selected_category() {
        format!(" Tasks - {} ", cat.name)
    } else {
        " Tasks ".to_string()
    };

    let border_color = if app.pane_focus == PaneFocus::Tasks {
        Color::Yellow
    } else {
        Color::Green
    };

    let task_list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(border_color)),
    );

    f.render_widget(task_list, area);
}

fn draw_focus_task_list(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            task_to_list_item(
                task,
                i == app.selected_task_idx,
                app.is_task_marked(task.id),
            )
        })
        .collect();

    let border_color = if app.pane_focus == PaneFocus::Tasks {
        Color::Yellow
    } else {
        Color::Magenta
    };

    let task_list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Focus Mode (Due within 24h) ")
            .border_style(Style::default().fg(border_color)),
    );

    f.render_widget(task_list, area);
}

fn task_to_list_item(task: &Task, selected: bool, is_marked: bool) -> ListItem<'_> {
    let status_marker = match task.status {
        TaskStatus::Done => "[x]",
        TaskStatus::Todo => "[ ]",
        TaskStatus::Blocked => "[!]",
    };

    let mut title = task.title.clone();
    if task.status == TaskStatus::Done {
        title = title
            .chars()
            .map(|c| format!("{}\u{0336}", c))
            .collect::<String>()
            + "\u{0336}";
    }

    let priority_indicator = match task.priority {
        Priority::High => "! ",
        Priority::Medium => "  ",
        Priority::Low => "  ",
    };

    // Mark indicator for deletion
    let mark_indicator = if is_marked { "[D] " } else { "" };

    let line = Line::from(vec![
        Span::styled(
            priority_indicator,
            Style::default()
                .fg(task.priority.color())
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            mark_indicator,
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!("{} ", status_marker)),
        Span::raw(title),
    ]);

    let style = if selected {
        Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let mut lines = vec![line];

    // Show due date if present
    if let Some(due) = task.due_date {
        let due_str = due.format(DATE_FORMAT).to_string();
        let due_color = if task.is_overdue() {
            Color::Red
        } else {
            Color::Gray
        };
        lines.push(Line::from(vec![
            Span::raw("    "),
            Span::styled(format!("Due: {}", due_str), Style::default().fg(due_color)),
        ]));
    }

    ListItem::new(Text::from(lines)).style(style)
}

fn draw_task_details(f: &mut Frame, app: &App, area: Rect) {
    let border_color = if app.pane_focus == PaneFocus::Details {
        Color::Yellow
    } else {
        Color::Gray
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Task Details ")
        .border_style(Style::default().fg(border_color));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(task) = app.get_selected_task() {
        let mut text_lines = vec![];

        // Title
        text_lines.push(Line::from(vec![
            Span::styled("Title: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(&task.title),
        ]));

        text_lines.push(Line::from(""));

        // Priority
        text_lines.push(Line::from(vec![
            Span::styled("Priority: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                task.priority.as_str(),
                Style::default()
                    .fg(task.priority.color())
                    .add_modifier(Modifier::BOLD),
            ),
        ]));

        // Status
        let status_text = match task.status {
            TaskStatus::Todo => "To Do",
            TaskStatus::Done => "Done",
            TaskStatus::Blocked => "Blocked",
        };
        let status_color = match task.status {
            TaskStatus::Todo => Color::Gray,
            TaskStatus::Done => Color::Green,
            TaskStatus::Blocked => Color::Red,
        };
        text_lines.push(Line::from(vec![
            Span::styled("Status: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(status_text, Style::default().fg(status_color)),
        ]));

        // Due date - show both relative and absolute
        let due_text = if let Some(_due) = task.due_date {
            let relative = task.format_due_date();
            let absolute = task.format_due_date_absolute();
            if relative != absolute {
                format!("{} ({})", relative, absolute)
            } else {
                relative
            }
        } else {
            "-".to_string()
        };
        text_lines.push(Line::from(vec![
            Span::styled("Due: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(due_text),
        ]));

        // Created
        text_lines.push(Line::from(vec![
            Span::styled("Created: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(task.format_created_at()),
        ]));

        // Blocked by
        if let Some(blocked_id) = task.blocked_by_task_id {
            text_lines.push(Line::from(""));
            text_lines.push(Line::from(vec![
                Span::styled("Blocked by Task #", Style::default().fg(Color::Red)),
                Span::styled(blocked_id.to_string(), Style::default().fg(Color::Red)),
            ]));
        }

        text_lines.push(Line::from(""));
        text_lines.push(Line::from(vec![Span::styled(
            "Notes:",
            Style::default().add_modifier(Modifier::BOLD),
        )]));

        // Description
        if let Some(desc) = &task.description {
            text_lines.push(Line::from(desc.as_str()));
        } else {
            text_lines.push(Line::from("No notes added. Press 'e' to edit."));
        }

        let paragraph = Paragraph::new(Text::from(text_lines))
            .wrap(Wrap { trim: true })
            .block(Block::default().padding(Padding::horizontal(1)));

        f.render_widget(paragraph, inner);
    } else {
        let msg = Paragraph::new("No task selected")
            .alignment(Alignment::Center)
            .block(Block::default().padding(Padding::vertical(inner.height / 2)));
        f.render_widget(msg, inner);
    }
}

fn draw_bottom_bar(f: &mut Frame, app: &App, area: Rect) {
    let help_text = match app.view_mode {
        ViewMode::CategoryView => {
            "[↑/k]Up [↓/j]Down [←/h]Pane← [→/l]Pane→ [a]Add [e]Edit [m]Mark [D]DelMarked [d]Del [q]Quit"
        }
        ViewMode::FocusView => {
            "[↑/k]Up [↓/j]Down [←/h]Pane← [→/l]Pane→ [a]Add [e]Edit [m]Mark [D]DelMarked [d]Del [f]Normal [q]Quit"
        }
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(20)])
        .split(area);

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::White).bg(Color::Blue))
        .alignment(Alignment::Left)
        .block(Block::default());

    let mode_text = match app.view_mode {
        ViewMode::CategoryView => "Normal",
        ViewMode::FocusView => "FOCUS",
    };
    let mode_color = match app.view_mode {
        ViewMode::CategoryView => Color::Green,
        ViewMode::FocusView => Color::Magenta,
    };

    let mode_indicator = Paragraph::new(mode_text)
        .style(
            Style::default()
                .fg(Color::Black)
                .bg(mode_color)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(Block::default());

    f.render_widget(help, chunks[0]);
    f.render_widget(mode_indicator, chunks[1]);

    // Status message
    if !app.status_message.is_empty() {
        let status = Paragraph::new(app.status_message.clone())
            .style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Right);
        f.render_widget(status, chunks[0]);
    }
}

fn draw_input_dialog(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 40, f.size());

    let title = match app.input_mode {
        InputMode::Adding => " Add Task ",
        InputMode::Editing => " Edit Task ",
        _ => "",
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(inner);

    let fields = [
        InputField::Title,
        InputField::Description,
        InputField::Priority,
        InputField::DueDate,
        InputField::Category,
    ];

    for (i, field) in fields.iter().enumerate() {
        let label = field.label();
        let value = if *field == app.input_field {
            app.input_buffer.clone()
        } else if let Some(ref task) = app.edit_task {
            match field {
                InputField::Title => task.title.clone(),
                InputField::Description => task.description.clone().unwrap_or_default(),
                InputField::Priority => task.priority.as_str().to_string(),
                // Show absolute date in inactive field so user can see the actual date
                InputField::DueDate => task.format_due_date_absolute(),
                InputField::Category => app
                    .categories
                    .iter()
                    .position(|c| c.id == task.category_id)
                    .map(|idx| app.categories[idx].name.clone())
                    .unwrap_or_default(),
            }
        } else {
            String::new()
        };

        let is_active = *field == app.input_field;
        let border_style = if is_active {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        };

        let display_value = if is_active {
            format!("{}█", value) // Add cursor
        } else {
            value
        };

        let field_block = Block::default()
            .borders(Borders::ALL)
            .title(label)
            .border_style(border_style);

        let paragraph = Paragraph::new(display_value).block(field_block);
        f.render_widget(paragraph, chunks[i]);
    }

    // Help text
    let help = Paragraph::new("[Tab]Next [Shift+Tab]Prev [Enter]Save&Exit [Esc]Save&Exit")
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    f.render_widget(help, chunks[5]);
}

fn draw_confirm_dialog(f: &mut Frame, app: &App) {
    let area = centered_rect(40, 20, f.size());

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Confirm Delete ")
        .border_style(Style::default().fg(Color::Red));

    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);

    let text = if let Some(task) = app.get_selected_task() {
        format!("Delete '{}' ?\n\n[y] Yes  [n] No", task.title)
    } else {
        "Delete this task?\n\n[y] Yes  [n] No".to_string()
    };

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::default().padding(Padding::vertical(inner.height / 3)));

    f.render_widget(paragraph, inner);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
