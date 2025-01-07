use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use std::io::{self, BufRead};

pub enum InputAction {
    Type(char),
    Backspace,
    MoveUp,
    MoveDown,
    Accept,
    Quit,
    None,
}

pub struct InputHandler;

impl InputHandler {
    pub fn new() -> Self {
        Self
    }

    pub fn handle_event(&self, event: Event) -> io::Result<InputAction> {
        match event {
            Event::Key(KeyEvent {
                code,
                modifiers,
                ..
            }) => Ok(match (code, modifiers) {
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => InputAction::Quit,
                (KeyCode::Char(c), KeyModifiers::NONE) => InputAction::Type(c),
                (KeyCode::Backspace, _) => InputAction::Backspace,
                (KeyCode::Up, _) => InputAction::MoveUp,
                (KeyCode::Down, _) => InputAction::MoveDown,
                (KeyCode::Enter, _) => InputAction::Accept,
                (KeyCode::Esc, _) => InputAction::Quit,
                _ => InputAction::None,
            }),
            _ => Ok(InputAction::None),
        }
    }
}
pub struct InputReader;

impl InputReader {
    pub fn read_all_lines() -> io::Result<Vec<String>> {
        let stdin = io::stdin();
        let stdin_handle = stdin.lock();
        let reader = io::BufReader::new(stdin_handle);
        let mut lines = Vec::new();

        for line in reader.lines() {
            match line {
                Ok(line) if !line.trim().is_empty() => {
                    lines.push(line);
                }
                Ok(_) => continue, // Skip empty lines
                Err(e) => {
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        format!("Failed to read input: {}", e)
                    ));
                }
            }
        }

        if lines.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "No input received"
            ));
        }

        Ok(lines)
    }
}
