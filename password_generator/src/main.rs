use clap::Parser;
use colored::*;
use rand::Rng;
use std::collections::HashSet;

#[derive(Parser, Debug)]
#[command(
    name = "password_generator",
    about = "A CLI tool to generate strong random passwords",
    version = "1.0",
    author = "Gurkamal"
)]
struct Args {
    #[arg(short = 'L', long, default_value = "12")]
    length: usize,

    #[arg(short = 'u', long, default_value = "true")]
    uppercase: bool,

    #[arg(short = 'l', long, default_value = "true")]
    lowercase: bool,

    #[arg(short = 'n', long, default_value = "true")]
    numbers: bool,

    #[arg(short = 's', long, default_value = "true")]
    special: bool,

    #[arg(short = 'c', long, default_value = "1")]
    count: usize,
}

fn main() {
    let args = Args::parse();

    if !args.uppercase && !args.lowercase && !args.numbers && !args.special {
        eprintln!("{}", "Error: At least one character type must be selected".red());
        std::process::exit(1);
    }

    if args.length < 4 {
        eprintln!("{}", "Error: Password length must be at least 4 characters".red());
        std::process::exit(1);
    }

    for i in 0..args.count {
        let password = generate_password(&args);
        let strength = calculate_password_strength(&password);
        
        println!("\nPassword #{}: {}", i + 1, password.green());
        println!("Strength: {}", format!("{:.1}%", strength).yellow());
        print_password_stats(&password);
    }
}

fn generate_password(args: &Args) -> String {
    let mut rng = rand::thread_rng();
    let mut chars = Vec::new();
    let mut required_chars = Vec::new();

    if args.uppercase {
        chars.extend('A'..='Z');
        required_chars.push(('A'..='Z').nth(rng.gen_range(0..26)).unwrap());
    }
    if args.lowercase {
        chars.extend('a'..='z');
        required_chars.push(('a'..='z').nth(rng.gen_range(0..26)).unwrap());
    }
    if args.numbers {
        chars.extend('0'..='9');
        required_chars.push(('0'..='9').nth(rng.gen_range(0..10)).unwrap());
    }
    if args.special {
        chars.extend("!@#$%^&*()_+-=[]{}|;:,.<>?".chars());
        required_chars.push("!@#$%^&*()_+-=[]{}|;:,.<>?".chars().nth(rng.gen_range(0..26)).unwrap());
    }

    let mut password: Vec<char> = required_chars;
    
    while password.len() < args.length {
        password.push(chars[rng.gen_range(0..chars.len())]);
    }

    for i in (1..password.len()).rev() {
        let j = rng.gen_range(0..=i);
        password.swap(i, j);
    }

    password.into_iter().collect()
}

fn calculate_password_strength(password: &str) -> f64 {
    let length = password.len() as f64;
    let unique_chars = password.chars().collect::<HashSet<char>>().len() as f64;
    let has_uppercase = password.chars().any(|c| c.is_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_lowercase());
    let has_numbers = password.chars().any(|c| c.is_numeric());
    let has_special = password.chars().any(|c| !c.is_alphanumeric());

    let char_types = [has_uppercase, has_lowercase, has_numbers, has_special]
        .iter()
        .filter(|&&x| x)
        .count() as f64;

    let length_score = (length / 20.0).min(1.0) * 40.0;
    let variety_score = (unique_chars / length) * 20.0;
    let complexity_score = (char_types / 4.0) * 40.0;

    length_score + variety_score + complexity_score
}

fn print_password_stats(password: &str) {
    println!("Statistics:");
    println!("- Length: {}", password.len());
    println!("- Unique characters: {}", password.chars().collect::<HashSet<char>>().len());
    println!("- Contains uppercase: {}", password.chars().any(|c| c.is_uppercase()));
    println!("- Contains lowercase: {}", password.chars().any(|c| c.is_lowercase()));
    println!("- Contains numbers: {}", password.chars().any(|c| c.is_numeric()));
    println!("- Contains special characters: {}", password.chars().any(|c| !c.is_alphanumeric()));
}

