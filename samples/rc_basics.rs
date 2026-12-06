// Rc: shared ownership by counting (clone bumps the count, the last drop
// frees); Weak: a non-owning pointer, upgrade() fails once it's gone.
use std::rc::{Rc, Weak};

fn main() {
    let a = Rc::new(String::from("hello"));
    println!("{} {}", a, Rc::strong_count(&a));
    let b = Rc::clone(&a);
    let c = a.clone();
    println!("{} {} {}", b, c.len(), Rc::strong_count(&a));
    let w: Weak<String> = Rc::downgrade(&a);
    println!("{} {}", Rc::weak_count(&a), Rc::ptr_eq(&a, &b));
    drop(b);
    drop(c);
    println!("{}", Rc::strong_count(&a));
    println!("{:?}", w.upgrade());
    drop(a);
    println!("{:?}", w.upgrade());
    let empty: Weak<i32> = Weak::new();
    println!("{:?}", empty.upgrade());
}
