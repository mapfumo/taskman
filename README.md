# TaskMan

A fast, keyboard-driven TUI task manager for the terminal. Built with Rust and SQLite.

```
┌─────────────────────────────────────────────────────────────────────────┐
│ TaskMan                  [General]    [Work]    [Urgent]                │
├──────────────┬───────────────────────────────┬──────────────────────────┤
│              │                               │  Title: Review PCB       │
│  Categories  │  ! [ ] Review PCB layout      │  Priority: HIGH          │
│              │  [D] [ ] Buy LoRa modules     │  Due: Tomorrow           │
│  [General]   │  ! [ ] Flash bootloader       │  Created: 21-02-2026     │
│  [Work]      │                               │  ─────────────────────── │
│  [Urgent]    │                               │  Notes:                  │
│              │                               │  Check UART connections  │
├──────────────┴───────────────────────────────┴──────────────────────────┤
│ [↑/k]Up [↓/j]Down [←/h]Pane← [→/l]Pane→ [m]Mark [D]DelMarked [a]Add [q]Quit│
└─────────────────────────────────────────────────────────────────────────┘
```

## Why TaskMan?

- **No mouse needed** - Everything is keyboard-driven
- **Add tasks in seconds** - From the shell without opening the TUI
- **Smart dates** - Type `tomorrow` or `+3` instead of full dates
- **Multi-delete** - Mark multiple tasks and delete them at once
- **Always available** - Single binary, no dependencies
- **Your data** - SQLite database you own and can back up

## Installation

### From Source

```bash
# Clone and build
git clone <repo-url>
cd taskman
cargo build --release

# Install to ~/.cargo/bin
cargo install --path .

# Or copy manually
sudo cp target/release/taskman /usr/local/bin/
```

### Requirements

- Rust 1.70+ (for building)
- Linux/macOS/Windows (terminal with Unicode support)

## Quick Start

```bash
# Launch the TUI
taskman

# Add a task quickly
taskman add "Fix UART baud rate"

# Add with priority and due date
taskman add "Deploy to production" -p high -d tomorrow

# List all tasks
taskman list
```

## CLI Usage

### Adding Tasks

```bash
# Simple task
taskman add "Review PCB layout"

# With priority (high/medium/low)
taskman add "Flash bootloader" -p high
taskman add "Clean workspace" -p low

# With smart dates
taskman add "Submit report" -d today
taskman add "Team meeting" -d tomorrow
taskman add "Weekly review" -d +7          # 7 days from now
taskman add "Pay rent" -d eom              # End of month
taskman add "Sprint planning" -d fri       # Next Friday
taskman add "Christmas party" -d 25-12-2026

# With category
taskman add "Debug UART" -c "Work"
taskman add "Buy groceries" -c "General"

# With description
taskman add "Fix bug" -D "Check buffer overflow in main.c"

# Combine everything
taskman add "Ship v2.0" -p high -d +3 -c "Urgent" -D "Final QA and deploy"
```

**Note:** When adding a task in the TUI, the due date defaults to +3 days (3 days from today) if you don't change it.
```

### Listing Tasks

```bash
# All tasks
taskman list

# Only urgent tasks (due within 24 hours)
taskman list --focus

# Custom database location
taskman --db ~/work-tasks.db list
```

## TUI Navigation

### Layout

The TUI has three panes:

| Pane | Purpose |
|------|---------|
| **Left** | Categories (General, Work, Urgent) |
| **Middle** | Task list for selected category |
| **Right** | Task details (priority, due date, notes) |

Yellow border shows which pane is active.

### Keybindings

| Action | Key |
|--------|-----|
| **Move cursor** | ↑/↓ or k/j |
| **Switch pane** | ←/→ or h/l |
| **Switch category** | [ / ] or < / > |
| **Add task** | a |
| **Edit task** | e or Enter |
| **Delete task** | d |
| **Delete marked** | D |
| **Mark for deletion** | m |
| **Clear marks** | c |
| **Toggle done** | Space |
| **Focus mode** | f |
| **Quit** | q |

### In Edit Mode

| Action | Key |
|--------|-----|
| **Next field** | Tab or ↓ |
| **Previous field** | Shift+Tab or ↑ |
| **Save & exit** | Enter or Esc |

### Multi-Delete

Delete multiple tasks at once:

1. Navigate to a task and press `m` to mark it (shows `[D]`)
2. Mark more tasks with `m`
3. Press `D` (shift+d) to delete all marked tasks
4. Press `c` to clear marks without deleting

Example workflow:
```
Task 1          ← Press 'm' → Task 1 [D]
Task 2          ← Press 'm' → Task 2 [D]
Task 3          
Task 4          ← Press 'm' → Task 4 [D]

Press 'D' → Tasks 1, 2, and 4 are deleted
```

## Smart Dates

Instead of typing full dates, use shortcuts:

| Input | Meaning | Example (if today is 21-02-2026) |
|-------|---------|----------------------------------|
| `today` | Today | 21-02-2026 |
| `tomorrow` | Tomorrow | 22-02-2026 |
| `yesterday` | Yesterday | 20-02-2026 |
| `+3` | N days from now | +3 → 24-02-2026 |
| `+7` | Next week | +7 → 28-02-2026 |
| `mon` | Next Monday | 23-02-2026 |
| `fri` | Next Friday | 27-02-2026 |
| `eom` | End of month | 28-02-2026 |
| `25-12-2026` | Standard format | 25-12-2026 |

## Visual Indicators

| Symbol | Meaning |
|--------|---------|
| `! ` | High priority |
| `[ ]` | Not done |
| `[x]` | Done (strikethrough) |
| `[!]` | Blocked |
| `[D]` | Marked for deletion |
| **Red** | High priority / Overdue |
| **Yellow** | Medium priority |
| **Gray** | Low priority / Done |

## Data & Storage

### Location

```
~/.local/share/taskman/tasks.db
```

### Backup & Sync

```bash
# Back up
cp ~/.local/share/taskman/tasks.db ~/backups/tasks-$(date +%Y%m%d).db

# Sync via Dropbox
taskman --db ~/Dropbox/tasks.db

# Work vs personal
taskman --db ~/.taskman-work.db
taskman --db ~/.taskman-personal.db
```

### Direct SQL Access

```bash
# Query with sqlite3
sqlite3 ~/.local/share/taskman/tasks.db "SELECT * FROM tasks;"
```

## Tips & Tricks

### Shell Aliases

```bash
# Add to ~/.bashrc or ~/.zshrc
alias t='taskman'
alias ta='taskman add'
alias tl='taskman list'
alias tf='taskman list --focus'

# Quick add with defaults
alias twork='taskman add -c Work'
alias turgent='taskman add -c Urgent -p high'
```

### Daily Workflow

```bash
# Morning: check what's due today
taskman list --focus

# Throughout the day: quick capture
ta "Fix the thing" -d today
ta "Meeting notes" -c Work

# Evening: review in TUI
taskman
```

### Date Examples

```bash
# This week
taskman add "Review PRs" -d +2
taskman add "Team lunch" -d wed

# Next week
taskman add "Sprint planning" -d +7
taskman add "Deploy" -d mon

# End of month
taskman add "Monthly report" -d eom
```

## Troubleshooting

### Garbled Display

If the UI looks broken:
- Ensure your terminal supports Unicode
- Try a different terminal (gnome-terminal, alacritty, iTerm2)
- Set `TERM=xterm-256color`

### Database Locked

If you see "database locked":
- Close other instances of taskman
- Check with: `lsof ~/.local/share/taskman/tasks.db`

### Reset Everything

```bash
# Remove database (WARNING: deletes all tasks)
rm ~/.local/share/taskman/tasks.db
```

## Building from Source

```bash
cd taskman

# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Install locally
cargo install --path .
```

## License

MIT License - See LICENSE file
