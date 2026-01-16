use std::io::{self, Write};

use crate::builtins;
use crate::parser;

pub fn run_shell() {
    let mut line = String::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("$ ");
        let _ = stdout.flush();

        line.clear();

        let n = match stdin.read_line(&mut line) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Read error: {}", e);
                continue;
            }
        };
        if n == 0 {
            break;
        }

        let raw = line.trim();
        if raw.is_empty() {
            continue;
        }

        let argv = match parser::split_argv_preserve_quotes(raw) {
            Ok(v) if !v.is_empty() => v,
            Ok(_) => continue,
            Err(e) => { eprintln!("{}", e); continue; }
        };

        match builtins::dispatch(&argv) {
            Ok(builtins::Action::Continue) => {}
            Ok(builtins::Action::Exit(code)) => std::process::exit(code),
            Err(msg) => eprintln!("{}", msg),
        }
    }
}
