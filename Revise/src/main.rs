use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    value: i32,
    parent: Weak<RefCell<Node>>,
    children: Vec<Rc<RefCell<Node>>>,
}

fn main() {
    let root = Rc::new(RefCell::new(Node {
        value: 0,
        parent: Weak::new(),
        children: Vec::new(),
    }));

    let child1 = Rc::new(RefCell::new(Node {
        value: 1,
        parent: Rc::downgrade(&root),
        children: Vec::new(),
    }));

    let child2 = Rc::new(RefCell::new(Node {
        value: 2,
        parent: Rc::downgrade(&root),
        children: Vec::new(),
    }));

    root.borrow_mut().children.push(child1.clone());
    root.borrow_mut().children.push(child2.clone());

    println!("Root: {:?}", root.borrow());
    println!("Child 1: {:?}", child1.borrow());
    println!("Child 2: {:?}", child2.borrow());
}
