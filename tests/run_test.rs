//! `rust-viz --test NAME`: one `#[test]` fn as the entry point, with
//! `cargo test`'s verdicts.

use rust_viz::interp::{InterpError, Interpreter};

const SRC: &str = r#"
fn double(x: i32) -> i32 {
    x * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        assert_eq!(double(4), 8);
    }

    #[test]
    fn wrong() {
        assert_eq!(double(1), 3);
    }

    #[test]
    #[should_panic]
    fn panics() {
        let v: Vec<i32> = Vec::new();
        v[0];
    }

    #[test]
    #[should_panic]
    fn never_panics() {}
}
"#;

#[test]
fn passing_test_ends_with_ok() {
    let (interp, r) = Interpreter::run_test(SRC, "doubles");
    r.unwrap();
    let last = interp.steps.last().unwrap();
    assert!(format!("{:?}", last.events).contains("test tests::doubles ... ok"));
}

#[test]
fn failing_assert_is_a_panic() {
    let (_, r) = Interpreter::run_test(SRC, "tests::wrong");
    assert!(matches!(r, Err(InterpError::Panic(_))), "{r:?}");
}

#[test]
fn should_panic_passes_only_if_it_panics() {
    Interpreter::run_test(SRC, "panics").1.unwrap();
    assert!(matches!(Interpreter::run_test(SRC, "never_panics").1, Err(InterpError::Panic(_))));
}

#[test]
fn unknown_test_name() {
    let (_, r) = Interpreter::run_test(SRC, "nope");
    assert!(matches!(r, Err(InterpError::CompileError(_))), "{r:?}");
}

#[test]
fn huge_heap_stops_early_instead_of_hanging() {
    let src = "struct N { next: Option<Box<N>> }
fn main() {
    let mut head: Option<Box<N>> = None;
    for _ in 0..1_000_000 {
        head = Some(Box::new(N { next: head.take() }));
    }
}";
    let t = std::time::Instant::now();
    let (_, r) = Interpreter::run_program(src);
    assert!(matches!(&r, Err(InterpError::Panic(m)) if m.contains("heap objects alive")), "{r:?}");
    assert!(t.elapsed().as_secs() < 20, "took {:?}", t.elapsed());
}

#[test]
fn deep_nesting_is_capped_only_in_the_display() {
    // The program's own `{:?}` prints all 12 levels, like rustc; the stack
    // pane shows `…` past 8.
    let src = "#[derive(Debug)]
struct N { next: Option<Box<N>> }
fn main() {
    let mut head: Option<Box<N>> = None;
    for _ in 0..12 {
        head = Some(Box::new(N { next: head.take() }));
    }
    println!(\"{head:?}\");
}";
    let (interp, r) = Interpreter::run_program(src);
    r.unwrap();
    assert_eq!(interp.output.matches("N {").count(), 12);
    let last = rust_viz::trace::render(&interp.steps);
    assert!(last.contains('…'));
}

#[test]
fn double_borrow_mut_panics_at_runtime() {
    let src = "use std::cell::RefCell;
fn main() {
    let c = RefCell::new(1);
    let first = c.borrow_mut();
    let second = c.borrow_mut();
    println!(\"{first} {second}\");
}";
    let (_, r) = Interpreter::run_program(src);
    assert!(matches!(&r, Err(InterpError::Panic(m)) if m.contains("RefCell already borrowed")), "{r:?}");
}

#[test]
fn rc_cycle_is_reported_as_a_leak() {
    let src = "use std::cell::RefCell;
use std::rc::Rc;
struct N { other: Option<Rc<RefCell<N>>> }
fn main() {
    let a = Rc::new(RefCell::new(N { other: None }));
    let b = Rc::new(RefCell::new(N { other: Some(Rc::clone(&a)) }));
    a.borrow_mut().other = Some(Rc::clone(&b));
}";
    let (interp, r) = Interpreter::run_program(src);
    r.unwrap();
    let trace = rust_viz::trace::render(&interp.steps);
    assert!(trace.contains("leaked: #0 (strong 1), #1 (strong 1)"), "{trace}");
}

#[test]
fn debug_printing_an_rc_cycle_is_a_stack_overflow_not_a_crash() {
    let src = "use std::cell::RefCell;
use std::rc::Rc;
#[derive(Debug)]
struct N { other: Option<Rc<RefCell<N>>> }
fn main() {
    let a = Rc::new(RefCell::new(N { other: None }));
    let b = Rc::new(RefCell::new(N { other: Some(Rc::clone(&a)) }));
    a.borrow_mut().other = Some(Rc::clone(&b));
    println!(\"{a:?}\");
}";
    let (_, r) = Interpreter::run_program(src);
    assert!(matches!(&r, Err(InterpError::Panic(m)) if m.contains("stack overflow")), "{r:?}");
}
