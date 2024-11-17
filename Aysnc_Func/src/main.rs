use std::fs::File;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let mut file = File::create("hello.txt")?;
    file.write_all(b"Hello, world!")?;

    let mut contents = String::new();
    File::open("hello.txt")?.read_to_string(&mut contents)?;
    println!("{}", contents);

    Ok(())
}
