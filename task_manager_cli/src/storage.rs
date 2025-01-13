use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use serde_json;
use crate::task::Task;

pub fn save_tasks(tasks: &Vec<Task>, file_path: &str) -> io::Result<()> {
    let json = serde_json::to_string(tasks)?;
    let mut file = File::create(file_path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

pub fn load_tasks(file_path: &str) -> io::Result<Vec<Task>> {
    if !Path::new(file_path).exists() {
        return Ok(Vec::new());
    }
    let file = File::open(file_path)?;
    let tasks = serde_json::from_reader(file)?;
    Ok(tasks)
}
