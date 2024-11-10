#[macro_export]
macro_rules! my_macro {
    () => {
        println!("Hello, world!");
    };
    ($x:expr) => {
        println!("{}", $x);
    };
    ($x:expr, $y:expr) => {
        println!("{} {}", $x, $y);
    };
}

fn main() {
    my_macro!();
    my_macro!(42);
    my_macro!("Hello", "world");
}
