use std::io::{stdin};
use std::collections::HashMap;

fn main() {
    let mut tasks: HashMap<usize, String> = HashMap::new();
    let mut next_id = 1;

    loop {
        println!("What do you want to do?");
        println!("1. Add task");
        println!("2. Remove task");
        println!("3. List tasks");
        println!("4. Quit");

        let mut choice = String::new();
        stdin().read_line(&mut choice).expect("Failed to read input");
        let choice: usize = choice.trim().parse().expect("Invalid input");

        match choice {
            1 => {
                println!("Enter task description:");
                let mut description = String::new();
                stdin().read_line(&mut description).expect("Failed to read input");
                tasks.insert(next_id, description.trim().to_string());
                next_id += 1;
                println!("Task added successfully!");
            }
            2 => {
                println!("Enter task ID to remove:");
                let mut id_str = String::new();
                stdin().read_line(&mut id_str).expect("Failed to read input");
                let id: usize = id_str.trim().parse().expect("Invalid input");
                tasks.remove(&id);
                println!("Task removed successfully!");
            }
            3 => {
                println!("Your tasks:");
                for (id, task) in &tasks {
                    println!("{}: {}", id, task);
                }
            }
            4 => {
                println!("Exiting...");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }
}

