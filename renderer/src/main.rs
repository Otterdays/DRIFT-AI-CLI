//! Drift Renderer - Rust-based immediate-mode terminal renderer
//! Target: <1ms frame time, 144fps capable

use std::io;
use std::time::{Duration, Instant};
use crossterm::{execute, terminal::{self, EnterAlternateScreen, LeaveAlternateScreen}};
use crossterm::event::KeyCode;
use ratatui::{backend::CrosstermBackend, Terminal};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::style::{Color, Style};
use ratatui::layout::{Layout, Constraint, Direction};

mod grid;
mod event_loop;
mod wire;
mod pty;

use grid::Grid;
use event_loop::{poll_event, DriftEvent};
use wire::WireClient;
use pty::PtyBridge;

fn main() -> io::Result<()> {
    // Setup terminal
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize grid (will be used for cell-based diffing)
    let size = terminal.size()?;
    let mut grid = Grid::new(size.width as usize, size.height as usize);
    
    // Connect to agent
    let wire = WireClient::connect("127.0.0.1:9999");
    let mut agent_output = String::new();
    let agent_status = if wire.is_some() { "Connected" } else { "No agent" };
    
    // Spawn PTY shell
    let mut pty = PtyBridge::spawn_shell();
    let mut shell_output: Vec<String> = Vec::new();
    let pty_status = if pty.is_some() { "Shell ready" } else { "No PTY" };
    
    // Frame timing
    let mut frame_count: u64 = 0;
    let start_time = Instant::now();
    let mut last_frame = Instant::now();
    let mut running = true;

    while running {
        // Check for agent messages (non-blocking)
        if let Some(ref client) = wire {
            while let Some(msg) = client.try_recv() {
                if msg.msg_type == "token" {
                    agent_output.push_str(&msg.payload);
                }
            }
        }
        
        // Check for PTY output (non-blocking)
        if let Some(ref _pty_bridge) = pty {
            while let Some(line) = _pty_bridge.try_recv() {
                shell_output.push(line);
                if shell_output.len() > 100 { shell_output.remove(0); } // Keep last 100 lines
            }
        }
        
        // Event-driven: only render when needed
        if let Some(event) = poll_event(Duration::from_millis(16)) {
            match event {
                DriftEvent::Input(KeyCode::Esc) => {
                    running = false;
                }
                DriftEvent::Input(KeyCode::Char(c)) => {
                    if let Some(ref mut p) = pty {
                        let _ = p.send(&c.to_string());
                    }
                }
                DriftEvent::Input(KeyCode::Enter) => {
                    if let Some(ref mut p) = pty {
                        let _ = p.send("\r\n");
                    }
                }
                DriftEvent::Input(KeyCode::Backspace) => {
                    if let Some(ref mut p) = pty {
                        let _ = p.send("\x08");
                    }
                }
                DriftEvent::Resize(w, h) => {
                    grid = Grid::new(w as usize, h as usize);
                }
                _ => {}
            }
        }

        // Render frame
        terminal.draw(|frame| {
            let area = frame.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),  // Status
                    Constraint::Min(5),     // Shell
                    Constraint::Length(5),  // Agent
                ])
                .split(area);
            
            let elapsed = start_time.elapsed().as_secs_f64();
            let fps = frame_count as f64 / elapsed.max(0.001);
            let frame_time = last_frame.elapsed().as_micros() as f64 / 1000.0;
            
            // Status bar
            let status = format!(
                " {}x{} │ {:.0} FPS │ {:.2}ms │ {} │ {}",
                grid.width, grid.height, fps, frame_time, pty_status, agent_status
            );
            let status_bar = Paragraph::new(status)
                .block(Block::default().borders(Borders::ALL).title(" DRIFT v0.1.0 "))
                .style(Style::default().fg(Color::Cyan));
            frame.render_widget(status_bar, chunks[0]);
            
            // Shell output
            let shell_text = shell_output.join("\n");
            let shell_widget = Paragraph::new(shell_text)
                .block(Block::default().borders(Borders::ALL).title(" Shell (type here, ESC to quit) "))
                .style(Style::default().fg(Color::White));
            frame.render_widget(shell_widget, chunks[1]);
            
            // Agent output area
            let output = Paragraph::new(agent_output.clone())
                .block(Block::default().borders(Borders::ALL).title(" Agent "))
                .style(Style::default().fg(Color::Green));
            frame.render_widget(output, chunks[2]);
        })?;
        
        frame_count += 1;
        last_frame = Instant::now();
    }

    // Cleanup
    terminal::disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
