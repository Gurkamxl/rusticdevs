use structopt::StructOpt; 
mod task;
mod storage;
mod cli;

use std::io;
use cli::{Command, handle_command};
use storage::{save_tasks, load_tasks};

const FILE_PATH: &str = "tasks.json";

fn main() -> io::Result<()> {
    let mut tasks = load_tasks(FILE_PATH)?;
    let command = Command::from_args(); 
    handle_command(command, &mut tasks);
    save_tasks(&tasks, FILE_PATH)?;
    Ok(())
}
