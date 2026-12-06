// Ref/RefMut guards give their runtime borrow back when dropped.
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(3);
    {
        let mut v = shared.borrow_mut();
        v.push(4);
    }
    println!("{:?} {}", shared.borrow(), shared.borrow().len());
    let r1 = shared.borrow();
    let r2 = shared.borrow();
    println!("{} {}", r1[0], r2[3]);
    drop(r1);
    drop(r2);
    *shared.borrow_mut() = vec![9];
    println!("{:?}", other);
    let n = RefCell::new(5);
    *n.borrow_mut() += 1;
    println!("{}", n.borrow());
}
