// impl Drop: the user's drop(&mut self) runs first, then the fields it left.
// A linked list's default drop is recursive; a loop in Stack::drop frees
// one node at a time. Output order must match rustc exactly.
struct Node {
    val: i32,
    next: Option<Box<Node>>,
}
impl Drop for Node {
    fn drop(&mut self) {
        println!("drop node {}", self.val);
    }
}
struct Stack {
    head: Option<Box<Node>>,
}
impl Drop for Stack {
    fn drop(&mut self) {
        println!("stack drop starts");
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
        println!("stack drop ends");
    }
}
struct Plain {
    head: Option<Box<Node>>,
}
fn build() -> Option<Box<Node>> {
    let mut head = None;
    for i in 0..3 {
        head = Some(Box::new(Node { val: i, next: head }));
    }
    head
}
fn main() {
    {
        let _p = Plain { head: build() };
        println!("-- plain (default recursive drop):");
    }
    {
        let _s = Stack { head: build() };
        println!("-- stack (impl Drop loop):");
    }
    println!("end");
}
