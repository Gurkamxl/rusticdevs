use std::io::{self, Write};
use std::time::{Instant, Duration};
use rand::seq::SliceRandom;
use colored::*;
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode},
    event::{self, Event, KeyCode, KeyEvent},
};

const TEST_DURATION: Duration = Duration::from_secs(60);
const SAMPLE_TEXTS: &[&str] = &[
    "The quick brown fox jumps over the lazy dog.",
    "Programming is the art of telling another human what one wants the computer to do.",
    "Rust is blazingly fast and memory-efficient: with no runtime or garbage collector.",
];

struct TypingStats {
    wpm: f64,
    accuracy: f64,
    correct_chars: usize,
    wrong_chars: usize,
    total_chars: usize,
}

fn main() -> io::Result<()> {
    println!("Welcome to Typing Speed Test!");
    println!("Type the following text (press ESC to quit):\n");

    let sample = SAMPLE_TEXTS.choose(&mut rand::thread_rng()).unwrap();
    println!("{}\n", sample.blue());

    let mut typed = String::new();
    let mut correct_chars = 0;
    let mut wrong_chars = 0;
    
    enable_raw_mode()?;
    let start_time = Instant::now();
    
    loop {
        if let Event::Key(KeyEvent { code, .. }) = event::read()? {
            match code {
                KeyCode::Esc => break,
                KeyCode::Char(c) => {
                    print!("{}", c);
                    io::stdout().flush()?;
                    
                    typed.push(c);
                    let idx = typed.len() - 1;
                    
                    if idx < sample.len() {
                        if c == sample.chars().nth(idx).unwrap() {
                            correct_chars += 1;
                        } else {
                            wrong_chars += 1;
                        }
                    }
                }
                KeyCode::Backspace => {
                    if !typed.is_empty() {
                        typed.pop();
                        print!("\x08 \x08");
                        io::stdout().flush()?;
                    }
                }
                _ => {}
            }
        }

        if start_time.elapsed() >= TEST_DURATION {
            break;
        }
    }
    
    disable_raw_mode()?;
    
    let stats = calculate_stats(correct_chars, wrong_chars, typed.len(), start_time.elapsed());
    display_results(&stats);
    
    Ok(())
}

fn calculate_stats(correct: usize, wrong: usize, total: usize, duration: Duration) -> TypingStats {
    let minutes = duration.as_secs_f64() / 60.0;
    let words = total as f64 / 5.0; 
    let wpm = words / minutes;
    let accuracy = if total > 0 {
        (correct as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    TypingStats {
        wpm,
        accuracy,
        correct_chars: correct,
        wrong_chars: wrong,
        total_chars: total,
    }
}

fn display_results(stats: &TypingStats) {
    println!("\n\nTyping Test Results:");
    println!("WPM: {:.2}", stats.wpm.to_string().green());
    println!("Accuracy: {:.2}%", stats.accuracy.to_string().yellow());
    println!("Correct characters: {}", stats.correct_chars.to_string().green());
    println!("Wrong characters: {}", stats.wrong_chars.to_string().red());
    println!("Total characters: {}", stats.total_chars);
}
