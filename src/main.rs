pub mod app;
pub mod hamming;
pub mod ui;

use app::{App, AppMode};
use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;
use std::io;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let mut app = App::new();

    let app_result = run_app(&mut terminal, &mut app);

    ratatui::restore();
    app_result
}

fn run_app(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::ui(f, app))?;
        if let Event::Key(key) = event::read()? {
            match app.mode {
                // VERİ GİRİŞ EKRANI KONTROLLERİ
                AppMode::Input => match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('s') => app.toggle_data_size(),
                    KeyCode::Char('0') => app.push_input_char('0'),
                    KeyCode::Char('1') => app.push_input_char('1'),
                    KeyCode::Backspace => app.pop_input_char(),
                    KeyCode::Enter => {
                        if !app.input_buffer.is_empty() {
                            app.submit_input();
                        }
                    }
                    _ => {}
                },
                AppMode::Simulating => match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('i') => {
                        app.mode = AppMode::Input;
                        app.input_buffer.clear();
                    }
                    KeyCode::Right | KeyCode::Char('l') => app.previous_bit(),
                    KeyCode::Left | KeyCode::Char('h') => app.next_bit(),
                    KeyCode::Char(' ') | KeyCode::Enter => app.flip_selected_bit(),
                    _ => {}
                },
            }
        }
    }
}
