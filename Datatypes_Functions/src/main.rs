use std::io;

fn main() {
    // Integer types
    let a: i32 = 42;
    let b: u8 = 255;
    let c: i64 = -1234567890123456789;

    // Floating-point types
    let x: f32 = 3.14159;
    let y: f64 = 2.718281828459045;

    // Boolean type
    let is_true: bool = true;

    // Character type
    let ch: char = 'A';

    // Tuple type
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    // Array type
    let arr: [i32; 5] = [1, 2, 3, 4, 5];

    // String type
    let s: String = String::from("Hello, Rust!");

    // Printing values
    println!("Integer: {}", a);
    println!("Unsigned integer: {}", b);
    println!("Large integer: {}", c);
    println!("Float: {}", x);
    println!("Double: {}", y);
    println!("Boolean: {}", is_true);
    println!("Character: {}", ch);
    println!("Tuple: {:?}", tup);
    println!("Array: {:?}", arr);
    println!("String: {}", s);

    // Functions
    let result = add(10, 20);
    println!("Result of addition: {}", result);

    let area = calculate_area(5, 10);
    println!("Area of rectangle: {}", area);
}

fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn calculate_area(width: u32, height: u32) -> u32 {
    width * height
}
