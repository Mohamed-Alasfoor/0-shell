use std::fs;
use std::io::{self, Read, Write};
use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    if argv.len() < 2 {
        return Err("cat: missing operand".into());
    }
    for arg in argv.iter().skip(1) {
        let mut f = fs::File::open(arg).map_err(|e| format!("cat: {}: {}", arg, e))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| format!("cat: {}: {}", arg, e))?;
        io::stdout().write_all(&buf).map_err(|e| format!("cat: write: {}", e))?;
    }
    Ok(Action::Continue)
}
