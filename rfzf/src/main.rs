mod input;
mod finder;
mod ui;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType, disable_raw_mode, enable_raw_mode},
    QueueableCommand,
};
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use std::io::{self, Write};
use crate::input::InputReader;

struct Terminal {
    stdout: io::Stdout,
}

impl Terminal {
    fn new() -> io::Result<Terminal> {
        let stdout = io::stdout();
        enable_raw_mode()?;
        let mut terminal = Terminal { stdout };
        execute!(
            terminal.stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            cursor::Hide
        )?;
        Ok(terminal)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(self.stdout, cursor::Show);
        let _ = disable_raw_mode();
    }
}

struct FuzzyFinderState {
    query: String,
    selected: usize,
    window_start: usize,
}

impl FuzzyFinderState {
    fn new() -> Self {
        Self {
            query: String::new(),
            selected: 0,
            window_start: 0,
        }
    }
}

fn main() -> io::Result<()> {
    // Set up panic hook for cleanup
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, cursor::Show);
        original_hook(panic_info);
    }));

    // Read all input lines before initializing terminal raw mode
    let lines = InputReader::read_all_lines().map_err(|e| {
        io::Error::new(
            io::ErrorKind::Other,
            format!("Failed to initialize input reader: {}", e)
        )
    })?;

    // Now that we have our input, initialize the terminal
    let mut terminal = Terminal::new()?;
    let mut state = FuzzyFinderState::new();
    let matcher = SkimMatcherV2::default();
    
    loop {
        // Get terminal size
        let (_, term_height) = terminal::size()?;
        let max_results = (term_height - 3) as usize;

        // Get matches
        let mut matches: Vec<(i64, usize)> = lines
            .iter()
            .enumerate()
            .filter_map(|(idx, line)| {
                matcher
                    .fuzzy_match(line, &state.query)
                    .map(|score| (score, idx))
            })
            .collect();
        matches.sort_by(|a, b| b.0.cmp(&a.0));

        // Update selection bounds
        if !matches.is_empty() {
            state.selected = state.selected.min(matches.len() - 1);
            
            // Adjust window if selection is out of view
            if state.selected >= state.window_start + max_results {
                state.window_start = state.selected - max_results + 1;
            } else if state.selected < state.window_start {
                state.window_start = state.selected;
            }
        }

        // Clear screen and render
        execute!(
            terminal.stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;

        // Show search prompt
        terminal.stdout.queue(Print(format!("Search: {}\n", state.query)))?;
        terminal.stdout.queue(Print(format!(
            "{} matches ({}/{})\n",
            matches.len(),
            if matches.is_empty() { 0 } else { state.selected + 1 },
            matches.len()
        )))?;

        // Show results
        let visible_matches = matches
            .iter()
            .skip(state.window_start)
            .take(max_results);

        for (i, &(_score, idx)) in visible_matches.enumerate() {
            let line = &lines[idx];
            let is_selected = state.window_start + i == state.selected;
            
            // Show cursor for selected item
            terminal.stdout.queue(Print(if is_selected { "> " } else { "  " }))?;
            // Highlight matching characters
            if let Some(match_indices) = matcher.fuzzy_indices(line, &state.query) {
                let mut last_idx = 0;
                for &idx in match_indices.1.iter() {
                    // Print unhighlighted portion
                    terminal.stdout.queue(Print(&line[last_idx..idx]))?;
                    // Print highlighted character
                    terminal.stdout
                        .queue(SetForegroundColor(Color::Green))?
                        .queue(Print(&line[idx..idx + 1]))?
                        .queue(ResetColor)?;
                    last_idx = idx + 1;
                }
                // Print remaining unhighlighted portion
                terminal.stdout.queue(Print(&line[last_idx..]))?;
                    } else {
                        terminal.stdout.queue(Print(line))?;
                    }
                    terminal.stdout.queue(Print("\n"))?;
        }

        terminal.stdout.flush()?;
        // Handle input
        if let Event::Key(KeyEvent {
            code,
            modifiers,
            ..
        }) = event::read()?
        {
            match code {
                KeyCode::Enter => {
                    if !matches.is_empty() {
                        let selected_line = &lines[matches[state.selected].1];
                        // Clean up terminal
                        execute!(
                            terminal.stdout,
                            terminal::Clear(ClearType::All),
                            cursor::MoveTo(0, 0),
                            cursor::Show
                        )?;
                        disable_raw_mode()?;
                        println!("{}", selected_line);
                        break;
                    }
                }
                KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                    break;
                }
                KeyCode::Char(c) => {
                    state.query.push(c);
                    state.selected = 0;
                    state.window_start = 0;
                }
                KeyCode::Backspace => {
                    state.query.pop();
                    state.selected = 0;
                    state.window_start = 0;
                }
                KeyCode::Up => {
                    if state.selected > 0 {
                        state.selected -= 1;
                    }
                }
                KeyCode::Down => {
                    if !matches.is_empty() && state.selected < matches.len() - 1 {
                        state.selected += 1;
                    }
                }
                _ => {}
            }
        }
    }

    Ok(())
}
