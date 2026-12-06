// RefCell: borrow()/borrow_mut() checked at runtime; Rc<RefCell<T>> for
// shared and mutable; Weak back-pointers so nodes don't keep each other alive.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

struct Node {
    key: i32,
    val: String,
    prev: Option<Weak<RefCell<Node>>>,
    next: Option<Rc<RefCell<Node>>>,
}

fn main() {
    let a = Rc::new(RefCell::new(Node { key: 1, val: String::from("a"), prev: None, next: None }));
    let b = Rc::new(RefCell::new(Node { key: 2, val: String::from("b"), prev: None, next: None }));
    a.borrow_mut().next = Some(Rc::clone(&b));
    b.borrow_mut().prev = Some(Rc::downgrade(&a));
    let mut map: HashMap<i32, Rc<RefCell<Node>>> = HashMap::new();
    map.insert(1, Rc::clone(&a));
    map.insert(2, Rc::clone(&b));
    println!("{} {}", Rc::strong_count(&a), Rc::strong_count(&b));
    let found = map.get(&2).unwrap().clone();
    let back = found.borrow().prev.as_ref().unwrap().upgrade().unwrap();
    println!("{} {}", back.borrow().key, back.borrow().val);
    if let Some(next) = &a.borrow().next {
        println!("next {}", next.borrow().key);
    }
    found.borrow_mut().val.push('!');
    println!("{}", b.borrow().val);
    let taken = a.borrow_mut().next.take();
    println!("{} {}", taken.is_some(), Rc::strong_count(&b));
    map.remove(&1);
    println!("{}", Rc::strong_count(&a));
    drop(taken);
    drop(back);
    println!("{}", Rc::strong_count(&a));
}
