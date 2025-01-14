use clap::{Parser, Subcommand};
use chrono::NaiveDate;
use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

const FILE_PATH: &str = "expenses.json";

#[derive(Serialize, Deserialize, Debug)]
struct Expense {
    id: u32,
    description: String,
    amount: f64,
    category: String,
    date: NaiveDate,
}

impl Expense {
    fn new(id: u32, description: String, amount: f64, category: String, date: NaiveDate) -> Self {
        Expense {
            id,
            description,
            amount,
            category,
            date,
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "expense_tracker", about = "A simple expense tracker CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Add a new expense
    Add {
        description: String,
        amount: f64,
        category: String,
        date: String,
    },
    /// List all expenses
    List,
    /// Generate a spending report
    Report,
}

fn save_expenses(expenses: &Vec<Expense>, file_path: &str) -> io::Result<()> {
    let json = serde_json::to_string(expenses)?;
    let mut file = File::create(file_path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

fn load_expenses(file_path: &str) -> io::Result<Vec<Expense>> {
    if !Path::new(file_path).exists() {
        return Ok(Vec::new());
    }
    let file = File::open(file_path)?;
    let expenses = serde_json::from_reader(file)?;
    Ok(expenses)
}

fn main() -> io::Result<()> {
    let args = Cli::parse();
    let mut expenses = load_expenses(FILE_PATH)?;

    match args.command {
        Command::Add {
            description,
            amount,
            category,
            date,
        } => {
            let id = expenses.len() as u32 + 1;
            let date = NaiveDate::parse_from_str(&date, "%Y-%m-%d").unwrap();
            expenses.push(Expense::new(id, description, amount, category, date));
            save_expenses(&expenses, FILE_PATH)?;
            println!("Expense added successfully!");
        }
        Command::List => {
            for expense in &expenses {
                println!(
                    "ID: {}, Description: {}, Amount: {}, Category: {}, Date: {}",
                    expense.id, expense.description, expense.amount, expense.category, expense.date
                );
            }
        }
        Command::Report => {
            let mut categories = std::collections::HashMap::new();
            for expense in &expenses {
                *categories.entry(&expense.category).or_insert(0.0) += expense.amount;
            }

            println!("Spending by Category:");
            for (category, amount) in categories {
                println!("{}: ${:.2}", category, amount);
            }
        }
    }

    Ok(())
}
