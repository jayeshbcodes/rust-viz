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
