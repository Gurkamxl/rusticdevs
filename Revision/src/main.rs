use std::io;
use rand::Rng;

fn main() {
    println!("Rust is installed and ready to go!");

    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..101);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            std::cmp::Ordering::Less => println!("Too small!"),
            std::cmp::Ordering::Greater => println!("Too big!"),
            std::cmp::Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }

    let x = 5;
    let y = 3.14; 
    let is_true = true;
    let character = 'A';
    let tuple = (1, "hello");
    let array = [1, 2, 3, 4, 5]; 
    let mut mutable_variable = 10; 

    fn add(x: i32, y: i32) -> i32 {
        x + y
    }

    let result = add(5, 3);
    println!("The sum is: {}", result);

    let number = 3;

    if number < 5 {
        println!("Condition is true");
    } else {
        println!("Condition is false");
    }

    let mut count = 0;
    while count < 5 {
        println!("Count: {}", count);
        count += 1;
    }

    for i in 1..=5 {
        println!("For loop: {}", i);
    }
}
