use std::io;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let mut input = String::new();

    println!("Enter the number of threads:");
    io::stdin().read_line(&mut input).expect("Failed to read input");

    let thread_count: usize = input.trim().parse().expect("Invalid input");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..thread_count {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
