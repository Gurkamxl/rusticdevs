use std::fs::File;
use std::io::{self, Read, Write};

fn main() -> Result<(), io::Error> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut output_file = File::create("output.txt")?;
    write!(output_file, "{}", contents)?;

    Ok(())
