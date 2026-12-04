// A singly linked stack: `Option<Box<Node>>` links, `take()` to unhook
// the head, partial moves out of a `Box`, `as_mut`/`as_deref` to borrow
// into the payload, and a user `Iterator` driven by `for` and std adapters.
struct Node<T> {
    val: T,
    next: Option<Box<Node<T>>>,
}
struct Stack<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}
impl<T> Stack<T> {
    fn new() -> Self {
        Stack { head: None, len: 0 }
    }
    fn push(&mut self, val: T) {
        let old = self.head.take();
        self.head = Some(Box::new(Node { val, next: old }));
        self.len += 1;
    }
    fn pop(&mut self) -> Option<T> {
        self.head.take().map(|n| {
            self.head = n.next;
            self.len -= 1;
            n.val
        })
    }
    fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.val)
    }
    fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|n| &mut n.val)
    }
    fn iter(&self) -> Iter<'_, T> {
        Iter { next: self.head.as_deref() }
    }
}
struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|n| {
            self.next = n.next.as_deref();
            &n.val
        })
    }
}
fn main() {
    let mut s = Stack::new();
    s.push(String::from("a"));
    s.push(String::from("b"));
    s.push(String::from("c"));
    if let Some(v) = s.peek_mut() { v.push('!'); }
    for v in s.iter() { print!("{v} "); }
    println!("{:?} {}", s.peek(), s.len);
    println!("{:?} {:?}", s.pop(), s.pop());
    println!("{}", s.iter().count());

    let mut s = Stack::new(); // a fresh stack
    s.push(String::from("a"));
    s.push(String::from("bb"));
    s.push(String::from("ccc"));
    let lens: Vec<usize> = s.iter().map(|v| v.len()).collect();
    println!("{lens:?}");
    let long = s.iter().filter(|v| v.len() > 1).count();
    println!("{long}");
    for v in s.iter().map(|v| v.len()) {
        print!("{v} ");
    }
    println!();
    let mut it = s.iter();
    it.next();
    println!("{:?} {}", it.next(), s.len);
}
