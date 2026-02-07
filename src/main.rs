use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame, Terminal,
};
use std::io;
use std::path::PathBuf;

mod git;
mod github;
mod project;

use project::ProjectManager;

struct App {
    projects: Vec<PathBuf>,
    selected_index: usize,
    list_state: ListState,
    status_message: String,
    project_manager: ProjectManager,
}

impl App {
    fn new() -> Result<Self> {
        let project_manager = ProjectManager::new()?;
        let projects = project_manager.scan_projects()?;
        
        let mut list_state = ListState::default();
        if !projects.is_empty() {
            list_state.select(Some(0));
        }

        Ok(Self {
            projects,
            selected_index: 0,
            list_state,
            status_message: "Forja TUI v0.1.0 - Presioná 'q' para salir".to_string(),
            project_manager,
        })
    }

    fn next(&mut self) {
        if self.projects.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= self.projects.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
        self.selected_index = i;
    }

    fn previous(&mut self) {
        if self.projects.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.projects.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
        self.selected_index = i;
    }

    fn get_selected_project(&self) -> Option<&PathBuf> {
        self.projects.get(self.selected_index)
    }

    fn refresh_projects(&mut self) -> Result<()> {
        self.projects = self.project_manager.scan_projects()?;
        if !self.projects.is_empty() && self.selected_index >= self.projects.len() {
            self.selected_index = self.projects.len() - 1;
            self.list_state.select(Some(self.selected_index));
        }
        self.status_message = format!("✅ {} proyectos encontrados", self.projects.len());
        Ok(())
    }
}

fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new()?;

    // Main loop
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => return Ok(()),
                KeyCode::Down | KeyCode::Char('j') => app.next(),
                KeyCode::Up | KeyCode::Char('k') => app.previous(),
                KeyCode::Char('r') => {
                    app.refresh_projects()?;
                }
                KeyCode::Char('s') => {
                    if let Some(project) = app.get_selected_project() {
                        match git::get_status(project) {
                            Ok(status) => {
                                app.status_message = format!("📊 {}", status);
                            }
                            Err(e) => {
                                app.status_message = format!("❌ Error: {}", e);
                            }
                        }
                    }
                }
                KeyCode::Char('c') => {
                    if let Some(project) = app.get_selected_project() {
                        match git::quick_commit(project, "Update from Forja") {
                            Ok(_) => {
                                app.status_message = "✅ Commit exitoso".to_string();
                            }
                            Err(e) => {
                                app.status_message = format!("❌ Error: {}", e);
                            }
                        }
                    }
                }
                KeyCode::Char('p') => {
                    if let Some(project) = app.get_selected_project() {
                        match git::push(project) {
                            Ok(_) => {
                                app.status_message = "✅ Push exitoso".to_string();
                            }
                            Err(e) => {
                                app.status_message = format!("❌ Error: {}", e);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn ui(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(0),     // Project list
            Constraint::Length(3),  // Status bar
        ])
        .split(f.size());

    // Header
    let header = Paragraph::new("🔧 FORJA - Aldra Project Manager")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, chunks[0]);

    // Project List
    let items: Vec<ListItem> = app
        .projects
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let project_name = p.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("???");
            
            let is_git = git::is_git_repo(p);
            let icon = if is_git { "📁" } else { "📂" };
            
            let content = format!("{} {}", icon, project_name);
            let style = if i == app.selected_index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            
            ListItem::new(content).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Proyectos"))
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );

    f.render_stateful_widget(list, chunks[1], &mut app.list_state);

    // Status Bar
    let help_text = vec![
        Span::raw("↑↓/jk: Navegar | "),
        Span::styled("s", Style::default().fg(Color::Green)),
        Span::raw(": Status | "),
        Span::styled("c", Style::default().fg(Color::Green)),
        Span::raw(": Commit | "),
        Span::styled("p", Style::default().fg(Color::Green)),
        Span::raw(": Push | "),
        Span::styled("r", Style::default().fg(Color::Green)),
        Span::raw(": Refresh | "),
        Span::styled("q", Style::default().fg(Color::Red)),
        Span::raw(": Quit"),
    ];

    let status = Paragraph::new(vec![
        Line::from(help_text),
        Line::from(app.status_message.as_str()),
    ])
    .block(Block::default().borders(Borders::ALL).title("Status"));
    
    f.render_widget(status, chunks[2]);
}
