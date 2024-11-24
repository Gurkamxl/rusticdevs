use std::io;

fn main() {
    println!("Welcome to the Adventure Game!");

    println!("You wake up in a dark room. Do you:");
    println!("1. Try to open the door.");
    println!("2. Search the room for a light source.");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read input");

    let choice: u32 = match choice.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid choice. Please enter 1 or 2.");
            return;
        }
    };

    match choice {
        1 => {
            println!("You try to open the door, but it's locked.");
            // ... continue the story ...
        }
        2 => {
            println!("You find a flashlight and turn it on.");
            // ... continue the story ...
        }
        _ => println!("Invalid choice."),
    }
}
