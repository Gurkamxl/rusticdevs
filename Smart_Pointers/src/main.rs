use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
}

fn main() {
    let person = Rc::new(RefCell::new(Person {
        name: String::from("Teji"),
        age: 30,
    }));

    let person1 = Rc::clone(&person);
    let person2 = Rc::clone(&person);

    person1.borrow_mut().age += 1;
    person2.borrow_mut().name = String::from("Guri");

    println!("Person 1: {:?}", person1.borrow());
    println!("Person 2: {:?}", person2.borrow());
}
