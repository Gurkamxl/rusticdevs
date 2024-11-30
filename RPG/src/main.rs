use std::io::{stdin, stdout, Write};
use rand::Rng;

struct Player {
    name: String,
    health: u32,
    attack: u32,
    inventory: Vec<String>,
}

fn main() {
    let mut player = Player {
        name: "Adventurer".to_string(),
        health: 100,
        attack: 10,
        inventory: Vec::new(),
    };

    println!("Welcome to the Dungeon, {}!", player.name);

    loop {
        println!("\nWhat do you want to do?");
        println!("1. Explore the dungeon");
        println!("2. Check inventory");
        println!("3. Quit");

        let mut choice = String::new();
        stdin().read_line(&mut choice).expect("Failed to read input");
        let choice: usize = choice.trim().parse().expect("Invalid input");

        match choice {
            1 => explore_dungeon(&mut player),
            2 => check_inventory(&player.inventory),
            3 => break,
            _ => println!("Invalid choice. Please try again."),
        }
    }

    println!("Game Over!");
}

fn explore_dungeon(player: &mut Player) {
    println!("You enter a dark, gloomy dungeon...");

    // Random encounter:
    let random_number = rand::thread_rng().gen_range(1..4);
    if random_number == 1 {
        encounter_monster(player);
    } else if random_number == 2 {
        find_treasure(player);
    } else {
        println!("You explore the dungeon, but find nothing of interest.");
    }
}

fn encounter_monster(player: &mut Player) {
    println!("You encounter a goblin!");

    let mut goblin_health = 20;
    let goblin_attack = 5;

    loop {
        println!("1. Attack");
        println!("2. Run away");

        let mut choice = String::new();
        stdin().read_line(&mut choice).expect("Failed to read input");
        let choice: usize = choice.trim().parse().expect("Invalid input");

        match choice {
            1 => {
                // Player attacks the goblin
                goblin_health -= player.attack;
                println!("You hit the goblin for {} damage.", player.attack);

                // Goblin attacks the player
                player.health -= goblin_attack;
                println!("The goblin hits you for {} damage.", goblin_attack);

                if goblin_health <= 0 {
                    println!("You defeated the goblin!");
                    player.inventory.push("Goblin's Sword".to_string());
                    break;
                } else if player.health <= 0 {
                    println!("You were defeated by the goblin.");
                    break;
                }
            }
            2 => {
                println!("You run away from the goblin.");
                break;
            }
            _ => {
                println!("Invalid choice. Please try again.");
            }
        }
    }
}

fn find_treasure(player: &mut Player) {
    let treasure = ["Gold", "Sword", "Potion"][rand::thread_rng().gen_range(0..3)].to_string();
player.inventory.push(treasure.clone());  // Clone the treasure before printing
println!("You found a {}!", treasure);
}

fn check_inventory(inventory: &[String]) {
    if inventory.is_empty() {
        println!("Your inventory is empty.");
    } else {
        println!("Your inventory:");
        for item in inventory {
            println!(" - {}", item);
        }
    }
}
