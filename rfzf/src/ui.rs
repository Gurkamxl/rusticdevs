// src/ui.rs
use std::io::{self, Write};
use crossterm::{
    cursor,
    terminal::{Clear, ClearType},
    QueueableCommand, style::{Print, SetForegroundColor, ResetColor, Color},
};
use crate::finder::Finder;

pub fn render(finder: &Finder) -> io::Result<()> {
    let mut stdout = io::stdout();
    
    // Clear screen and move cursor to top
    stdout.queue(cursor::MoveTo(0, 0))?;
    stdout.queue(Clear(ClearType::All))?;

    // Print prompt and query
    stdout.queue(SetForegroundColor(Color::Green))?;
    stdout.queue(Print("> "))?;
    stdout.queue(ResetColor)?;
    stdout.queue(Print(&finder.query()))?;
    stdout.queue(Print("\n\n"))?;

    // Print matches
    for (i, &(_, idx)) in finder.matches().iter().enumerate().take(10) {
        let item = finder.get_item(idx);
        if i == finder.selected() {
            stdout.queue(SetForegroundColor(Color::Cyan))?;
            stdout.queue(Print("➤ "))?;
            stdout.queue(Print(item))?;
            stdout.queue(ResetColor)?;
        } else {
            stdout.queue(Print("  "))?;
            stdout.queue(Print(item))?;
        }
        stdout.queue(Print("\n"))?;
    }

    stdout.flush()?;
    Ok(())
}
