use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];

    let file = File::open(filename).expect("Failed to open file");
    let reader = BufReader::new(file);

    // Use count() and handle potential errors with expect
    let count = reader.lines().count().expect("Could not count lines"); 
    println!("Number of lines in {}: {}", filename, count);
}
