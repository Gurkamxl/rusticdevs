use structopt::StructOpt;
use colored::*;

#[derive(StructOpt, Debug)]
#[structopt(name = "task_manager", about = "A simple task manager CLI")]
pub enum Command {
    Add {
        #[structopt(short, long)]
        description: String,
    },
    List,
    Complete {
        #[structopt(short, long)]
        id: u32,
    },
    Delete {
        #[structopt(short, long)]
        id: u32,
    },
}

pub fn handle_command(command: Command, tasks: &mut Vec<crate::task::Task>) {
    match command {
        Command::Add { description } => {
            let id = tasks.len() as u32 + 1;
            tasks.push(crate::task::Task::new(id, description));
            println!("{}", "Task added successfully!".green());
        }
        Command::List => {
            for task in tasks {
                let status = if task.completed {
                    "✓".green()
                } else {
                    "✗".red()
                };
                println!("{}: {} {}", task.id, task.description, status);
            }
        }
        Command::Complete { id } => {
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                task.completed = true;
                println!("{}", "Task marked as completed!".green());
            } else {
                println!("{}", "Task not found!".red());
            }
        }
        Command::Delete { id } => {
            if let Some(index) = tasks.iter().position(|t| t.id == id) {
                tasks.remove(index);
                println!("{}", "Task deleted successfully!".green());
            } else {
                println!("{}", "Task not found!".red());
            }
        }
    }
}
