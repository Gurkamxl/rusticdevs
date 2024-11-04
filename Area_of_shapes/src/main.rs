use std::io;

enum Shape {
    Circle { radius: f64 },
    Square { side: f64 },
    Rectangle { width: f64, height: f64 },
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Square { side } => side * side,
        Shape::Rectangle { width, height } => width * height,
    }
}

fn main() {
    println!("Enter the shape (circle, square, rectangle):");
    let mut shape_input = String::new();
    io::stdin().read_line(&mut shape_input).expect("Failed to read input");
    let shape_input = shape_input.trim().to_lowercase();

    let shape = match shape_input.as_str() {
        "circle" => {
            println!("Enter the radius:");
            let mut radius_str = String::new();
            io::stdin().read_line(&mut radius_str).expect("Failed to read input");
            let radius: f64 = radius_str.trim().parse().expect("Invalid radius");
            Shape::Circle { radius }
        }
        "square" => {
            println!("Enter the side length:");
            let mut side_str = String::new();
            io::stdin().read_line(&mut side_str).expect("Failed to read input");
            let side: f64 = side_str.trim().parse().expect("Invalid side length");
            Shape::Square { side }
        }
        "rectangle" => {
            println!("Enter the width:");
            let mut width_str = String::new();
            io::stdin().read_line(&mut width_str).expect("Failed to read input");
            let width: f64 = width_str.trim().parse().expect("Invalid width");

            println!("Enter the height:");
            let mut height_str = String::new();
            io::stdin().read_line(&mut height_str).expect("Failed to read input");
            let height: f64 = height_str.trim().parse().expect("Invalid height");
            Shape::Rectangle { width, height }
        }
        _ => panic!("Invalid shape"),
    };

    let area = area(&shape);
    println!("The area is: {}", area);
}
