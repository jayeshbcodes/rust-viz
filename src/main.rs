use rust_viz::interp::Interpreter;
use rust_viz::{trace, tui};

const USAGE: &str = "usage:
  rust-viz                 live REPL: type statements, watch memory update
  rust-viz <file.rs>       run a program, then step through it (n/p)
  rust-viz --trace <file>  print the step-by-step trace as text (`-` = stdin)
  rust-viz --json <file>   the trace as JSON, for editor integrations
  --test <name>            with any of the above: run that #[test] fn instead of main";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // `--test NAME` swaps the entry point from `main` to that test.
    let test = args.iter().position(|a| a == "--test").map(|i| {
        let name = args.get(i + 1).cloned().unwrap_or_else(|| {
            eprintln!("{USAGE}");
            std::process::exit(2);
        });
        args.drain(i..i + 2);
        name
    });
    let run = |source: &str| match &test {
        Some(name) => Interpreter::run_test(source, name),
        None => Interpreter::run_program(source),
    };
    let result = match args.as_slice() {
        [] => tui::run_live(Interpreter::new()),
        [flag, path] if flag == "--trace" => {
            let (interp, result) = run(&read(path));
            print!("{}", trace::render(&interp.steps));
            if let Err(e) = result {
                eprintln!("{e}");
                std::process::exit(1);
            }
            Ok(())
        }
        // Always exits 0 with any program error inside the JSON, so an
        // editor can still show the trace up to the error.
        [flag, path] if flag == "--json" => {
            let (interp, result) = run(&read(path));
            let err = result.err().map(|e| e.to_string());
            print!("{}", rust_viz::json::render(&interp.steps, &interp.output, err.as_deref()));
            Ok(())
        }
        [path] if !path.starts_with('-') => {
            let source = read(path);
            let (interp, result) = run(&source);
            tui::run(&interp.steps, &source, path, result.err().map(|e| e.to_string()))
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("tui error: {e}");
        std::process::exit(1);
    }
}

/// `-` reads the program from stdin (e.g. piped from an editor buffer).
fn read(path: &str) -> String {
    if path == "-" {
        let mut s = String::new();
        if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut s) {
            eprintln!("can't read stdin: {e}");
            std::process::exit(1);
        }
        return s;
    }
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("can't read {path}: {e}");
        std::process::exit(1);
    })
}
