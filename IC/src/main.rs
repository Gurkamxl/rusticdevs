use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter a list of numbers separated by spaces:");
    io::stdin().read_line(&mut input).expect("Failed to read input");

    let numbers: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|s| s.parse().expect("Invalid number"))
        .collect();

    // Filter even numbers and square them
    let even_squares: Vec<i32> = numbers
        .iter()
        .filter(|&x| x % 2 == 0)
        .map(|x| x * x)
        .collect();

    println!("Even squares: {:?}", even_squares);
}
